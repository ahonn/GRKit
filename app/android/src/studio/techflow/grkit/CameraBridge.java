package studio.techflow.grkit;

import android.Manifest;
import android.app.Activity;
import android.bluetooth.*;
import android.bluetooth.le.*;
import android.content.BroadcastReceiver;
import android.content.Context;
import android.content.Intent;
import android.content.IntentFilter;
import android.content.pm.PackageManager;
import android.net.*;
import android.net.wifi.WifiNetworkSpecifier;
import android.os.*;
import android.util.Base64;
import com.google.android.play.core.review.ReviewManager;
import com.google.android.play.core.review.ReviewManagerFactory;
import org.json.*;
import java.io.*;
import java.net.*;
import java.util.*;
import java.util.concurrent.*;

/** App-owned radio transport; the shared Rust state machine owns update policy. */
public final class CameraBridge {
    private static final int PERMISSIONS = 4701;
    private static final int SINGLE_PERMISSION = 4702;
    /** The longest a read the camera refused for want of pairing waits for the system pairing dialog. */
    private static final long PAIRING_WAIT_MS = 90_000;
    /**
     * How long a failed GATT operation waits for the link to report a drop.
     * Android ends an operation that a drop cut off before it reports the
     * drop, so the failure alone cannot tell a drop from a refusal.
     */
    private static final long LINK_LOSS_WAIT_MS = 1_000;
    /** The camera's Wi-Fi data write is 56 bytes in one request; the default MTU carries 20. */
    private static final int REQUESTED_MTU = 517;
    private static final String TAG = "GRKit";
    private static final long JOIN_POLL_MS = 250;
    /** The activity is in front: no system dialog covers it. */
    private static volatile boolean resumed;
    // Closing the camera access point after a cancel: taking the link back,
    // and each command on it.
    private static final long TEARDOWN_RECONNECT_TIMEOUT_MS = 6_000;
    private static final long TEARDOWN_COMMAND_TIMEOUT_MS = 2_000;
    /** Android 17 gates LAN traffic behind this permission for apps that target it. */
    private static final String LOCAL_NETWORK = "android.permission.ACCESS_LOCAL_NETWORK";
    private static final int LOCAL_NETWORK_API = 37;
    // Camera service and characteristic UUIDs come from Rust with each
    // operation. This is the standard notification descriptor.
    private static final UUID CCCD = uuid("00002902-0000-1000-8000-00805f9b34fb");
    private static final Handler MAIN = new Handler(Looper.getMainLooper());
    private static final ExecutorService RADIO = Executors.newSingleThreadExecutor();
    private static final ExecutorService HTTP = Executors.newFixedThreadPool(3);
    private static volatile Activity activity;
    private static Context receiverContext;
    private static volatile Session session;
    private static volatile Network cameraNetwork;
    private static volatile CompletableFuture<Network> joining;
    /** The answer to a single permission request: true, false, or null when the dialog gave none. */
    private static volatile CompletableFuture<Boolean> permissionAnswer;
    private static final Map<Long, HttpURLConnection> requests = new ConcurrentHashMap<>();
    private static final Set<Long> activeRequests = ConcurrentHashMap.newKeySet();
    private static final Set<Long> cancelledRequests = ConcurrentHashMap.newKeySet();
    private static ConnectivityManager.NetworkCallback networkCallback;
    private static volatile long generation;
    private static boolean scanning;
    private static boolean wantsScan;
    /** The advertised services a scan looks for, from the last scan request. */
    private static List<ScanFilter> scanFilters;
    /** A connect attempt is running; scanning stays paused until it ends. */
    private static volatile boolean connecting;
    private static boolean requestingPermissions;
    /** The user asked for a camera: the permission request may show. */
    private static boolean mayAsk;

    private CameraBridge() {}
    private static UUID uuid(String value) { return UUID.fromString(value); }
    private static native void complete(long id, String json, String error);
    private static native void event(String kind, String json);

    private static final BroadcastReceiver ADAPTER_STATE = new BroadcastReceiver() {
        @Override public void onReceive(Context context, Intent intent) {
            if (!BluetoothAdapter.ACTION_STATE_CHANGED.equals(intent.getAction())) return;
            int state = intent.getIntExtra(BluetoothAdapter.EXTRA_STATE, BluetoothAdapter.ERROR);
            if (state == BluetoothAdapter.STATE_ON) {
                resumeScan();
            } else if (state == BluetoothAdapter.STATE_OFF || state == BluetoothAdapter.STATE_TURNING_OFF) {
                stopScan();
                event("unavailable", "true");
            }
        }
    };

    public static void initialize(Activity host) {
        activity = host;
        if (receiverContext == null) {
            Context context = host.getApplicationContext();
            IntentFilter filter = new IntentFilter(BluetoothAdapter.ACTION_STATE_CHANGED);
            // Bluetooth broadcasts originate in a privileged process outside the app.
            // ACTION_STATE_CHANGED is a protected broadcast, not an app-supplied event.
            if (Build.VERSION.SDK_INT >= 33) {
                context.registerReceiver(ADAPTER_STATE, filter, Context.RECEIVER_EXPORTED);
            } else {
                context.registerReceiver(ADAPTER_STATE, filter);
            }
            receiverContext = context;
        }
    }

    public static void onResume() {
        resumed = true;
        resumeScan();
    }

    public static void onPause() {
        resumed = false;
    }

    private static void resumeScan() {
        // Returning from Settings may grant access. A denied permission must not
        // prompt again merely because the activity regained focus.
        if (!wantsScan || !radioPermissions()) return;
        // A connect attempt pauses scanning until it finishes or is cancelled.
        if (connecting) return;
        try { startScan(); }
        catch (SecurityException ignored) { event("unavailable", "true"); }
    }

    public static String remembered() {
        Activity host = activity;
        return host == null ? "null" : host.getSharedPreferences("camera", Context.MODE_PRIVATE)
                .getString("remembered", "null");
    }

    public static void saveRemembered(String json) {
        Activity host = activity;
        if (host == null || !host.getSharedPreferences("camera", Context.MODE_PRIVATE)
                .edit().putString("remembered", json).commit()) {
            throw new IllegalStateException("Camera preferences could not be saved");
        }
    }

    public static void execute(long id, String operation, String json) {
        if (operation.equals("cancelRequest")) {
            try {
                long original = new JSONObject(json).getLong("id");
                synchronized (activeRequests) {
                    if (activeRequests.contains(original)) cancelledRequests.add(original);
                }
                HttpURLConnection request = requests.remove(original);
                if (request != null) request.disconnect();
                complete(id, "null", null);
            } catch (JSONException error) { complete(id, null, "connection-lost"); }
            return;
        }
        if (operation.equals("network")) {
            // Answered at once: a radio operation in progress must not hold it.
            try { complete(id, networkSnapshot().toString(), null); }
            catch (Exception error) { complete(id, null, errorName(error)); }
            return;
        }
        if (operation.equals("share")) {
            MAIN.post(() -> {
                try {
                    JSONObject args = new JSONObject(json);
                    android.content.Intent send = new android.content.Intent(android.content.Intent.ACTION_SEND)
                            .setType("text/plain")
                            .putExtra(android.content.Intent.EXTRA_TEXT, args.getString("url"))
                            .putExtra(android.content.Intent.EXTRA_TITLE, args.optString("title"));
                    activity.startActivity(android.content.Intent.createChooser(send, null));
                    complete(id, "true", null);
                } catch (Exception error) { complete(id, "false", null); }
            });
            return;
        }
        if (operation.equals("review")) {
            MAIN.post(() -> {
                Activity host = activity;
                if (host != null) {
                    ReviewManager reviews = ReviewManagerFactory.create(host);
                    reviews.requestReviewFlow().addOnCompleteListener(request -> {
                        // Google Play has no dialog for this install, or the activity is gone.
                        if (!request.isSuccessful() || host.isFinishing() || host.isDestroyed()) return;
                        reviews.launchReviewFlow(host, request.getResult());
                    });
                }
                complete(id, "null", null);
            });
            return;
        }
        if (operation.equals("askName")) {
            MAIN.post(() -> {
                try {
                    NamePrompt.show(activity, new JSONObject(json), name ->
                            complete(id, name == null ? "null" : JSONObject.quote(name), null));
                } catch (Exception error) { complete(id, "null", null); }
            });
            return;
        }
        if (operation.equals("scan") || operation.equals("stopScan") || operation.equals("cancel")
                || operation.equals("finish") || operation.equals("release") || operation.equals("closeLink")) {
            MAIN.post(() -> {
                try {
                    if (operation.equals("scan")) {
                        JSONObject args = new JSONObject(json);
                        wantsScan = true;
                        if (args.optBoolean("ask")) mayAsk = true;
                        scanFilters = scanFilters(args.getJSONArray("services"));
                        startScan();
                    }
                    else if (operation.equals("stopScan")) { wantsScan = false; stopScan(); }
                    else if (operation.equals("finish")) finish();
                    else if (operation.equals("release")) releaseLink();
                    else if (operation.equals("closeLink")) closeLink();
                    else {
                        JSONObject args = new JSONObject(json);
                        String networkType = args.optString("network_type", "");
                        cancel(args.optBoolean("teardown"), networkType.isEmpty() ? null : uuid(networkType));
                    }
                    complete(id, "null", null);
                } catch (Exception error) { complete(id, null, errorName(error)); }
            });
            return;
        }
        long attempt = generation;
        if (operation.equals("http")) synchronized (activeRequests) { activeRequests.add(id); }
        (operation.equals("http") ? HTTP : RADIO).execute(() -> {
            try {
                JSONObject args = new JSONObject(json);
                Object result;
                switch (operation) {
                    case "bleConnect": bleConnect(args, attempt); result = JSONObject.NULL; break;
                    case "bleRead": case "bleWrite": case "bleSubscribe": case "bleWaitNotify": case "bleUnsubscribe":
                        result = gatt(operation, args, attempt); break;
                    case "join": join(args, attempt); result = JSONObject.NULL; break;
                    case "endSession": endSession(args, attempt); result = JSONObject.NULL; break;
                    case "settings": openSettings(); result = JSONObject.NULL; break;
                    case "localNetwork": result = JSONObject.quote(localNetworkAccess(args, attempt)); break;
                    case "http": result = http(id, args); break;
                    default: throw new Failure("connection-lost");
                }
                complete(id, result.toString(), null);
            } catch (Exception error) { complete(id, null, errorName(error)); }
            finally {
                synchronized (activeRequests) { activeRequests.remove(id); cancelledRequests.remove(id); }
            }
        });
    }

    private static String errorName(Exception error) {
        Throwable cause = error;
        while (cause instanceof ExecutionException && cause.getCause() != null) cause = cause.getCause();
        if (cause instanceof Failure) return cause.getMessage();
        if (cause instanceof SecurityException) return "bluetooth-unavailable";
        return "connection-lost";
    }

    private static BluetoothAdapter adapter() {
        Activity host = activity;
        BluetoothManager manager = host == null ? null : host.getSystemService(BluetoothManager.class);
        return manager == null ? null : manager.getAdapter();
    }

    private static boolean granted(String permission) {
        return activity != null && activity.checkSelfPermission(permission) == PackageManager.PERMISSION_GRANTED;
    }

    private static boolean radioPermissions() {
        return Build.VERSION.SDK_INT >= 31
                ? granted(Manifest.permission.BLUETOOTH_SCAN) && granted(Manifest.permission.BLUETOOTH_CONNECT)
                : granted(Manifest.permission.ACCESS_FINE_LOCATION);
    }

    private static void startScan() {
        if (!radioPermissions()) {
            if (mayAsk && !requestingPermissions && activity != null) {
                requestingPermissions = true;
                List<String> required = new ArrayList<>();
                if (Build.VERSION.SDK_INT >= 31) {
                    required.add(Manifest.permission.BLUETOOTH_SCAN);
                    required.add(Manifest.permission.BLUETOOTH_CONNECT);
                }
                if (Build.VERSION.SDK_INT <= 32) required.add(Manifest.permission.ACCESS_FINE_LOCATION);
                if (Build.VERSION.SDK_INT >= 33) required.add(Manifest.permission.NEARBY_WIFI_DEVICES);
                activity.requestPermissions(required.toArray(new String[0]), PERMISSIONS);
            }
            return;
        }
        BluetoothAdapter adapter = adapter();
        boolean unavailable = adapter == null || !adapter.isEnabled();
        event("unavailable", Boolean.toString(unavailable));
        if (unavailable || scanning || !wantsScan || scanFilters == null) return;
        BluetoothLeScanner scanner = adapter.getBluetoothLeScanner();
        if (scanner == null) return;
        scanner.startScan(scanFilters,
                new ScanSettings.Builder().setScanMode(ScanSettings.SCAN_MODE_LOW_LATENCY).build(), SCAN);
        scanning = true;
        event("scanning", "true");
    }

    private static List<ScanFilter> scanFilters(JSONArray services) throws JSONException {
        List<ScanFilter> filters = new ArrayList<>();
        for (int i = 0; i < services.length(); i++) {
            filters.add(new ScanFilter.Builder().setServiceUuid(new ParcelUuid(uuid(services.getString(i)))).build());
        }
        return filters;
    }

    public static void onRequestPermissionsResult(int code, String[] permissions, int[] results) {
        if (code == SINGLE_PERMISSION) {
            CompletableFuture<Boolean> waiting = permissionAnswer;
            // No result means the dialog closed without an answer.
            if (waiting != null) waiting.complete(results.length == 0 ? null
                    : results[0] == PackageManager.PERMISSION_GRANTED);
            return;
        }
        if (code != PERMISSIONS) return;
        requestingPermissions = false;
        if (radioPermissions()) startScan();
        else event("unavailable", "true");
    }

    private static void stopScan() {
        if (!scanning) return;
        scanning = false;
        event("scanning", "false");
        try {
            BluetoothAdapter adapter = adapter();
            if (adapter != null && adapter.getBluetoothLeScanner() != null)
                adapter.getBluetoothLeScanner().stopScan(SCAN);
        } catch (SecurityException ignored) { /* Permission can be revoked in Settings. */ }
    }

    private static final ScanCallback SCAN = new ScanCallback() {
        @Override public void onScanResult(int type, ScanResult result) {
            ScanRecord record = result.getScanRecord();
            if (record == null) return;
            try {
                byte[] data = record.getManufacturerSpecificData(0x065f);
                JSONArray manufacturer = new JSONArray();
                if (data != null) {
                    manufacturer.put(0x5f).put(0x06);
                    for (byte value : data) manufacturer.put(value & 255);
                }
                JSONArray services = new JSONArray();
                if (record.getServiceUuids() != null) for (ParcelUuid service : record.getServiceUuids()) {
                    services.put(service.toString());
                }
                // Rust reads power from each frame; freshness lives there.
                String id = result.getDevice().getAddress();
                event("scan", new JSONObject().put("id", id).put("name", record.getDeviceName())
                        .put("manufacturer", manufacturer).put("services", services)
                        .put("rssi", result.getRssi()).toString());
            } catch (JSONException | SecurityException ignored) { }
        }
        @Override public void onScanFailed(int error) {
            scanning = false;
            event("scanFailed", Integer.toString(error));
            event("unavailable", "true");
        }
    };

    /**
     * Open the link a Bluetooth setup runs on: pause scanning, let the scan
     * settle, then connect, ask for a larger MTU, discover, and watch Camera
     * Power. The setup's first encrypted read then follows other traffic on
     * the link, not the connect itself. Rust runs the setup steps on it
     * through {@link #gatt} and passes every timing value.
     */
    private static void bleConnect(JSONObject args, long attempt) throws Exception {
        if (!radioPermissions()) throw new Failure("bluetooth-unavailable");
        BluetoothAdapter adapter = adapter();
        if (adapter == null || !adapter.isEnabled()) throw new Failure("bluetooth-unavailable");
        connecting = true;
        MAIN.post(CameraBridge::stopScan);
        pause(args.getLong("settle_ms"), attempt);
        BluetoothDevice device;
        try { device = adapter.getRemoteDevice(args.getString("id")); }
        catch (IllegalArgumentException error) { throw new Failure("not-nearby"); }
        Session link = connectWithRetries(device, args, attempt);
        try { link.watchPower(uuid(args.getString("power_uuid"))); }
        catch (Exception error) {
            // The setup has no link to close yet: this connect closes it.
            link.close();
            if (errorName(error).equals("connection-lost") && link.disconnected) throw new Failure("ble-disconnected");
            throw error;
        }
    }

    /**
     * One GATT operation on the link {@link #bleConnect} opened for this
     * attempt. Runs on the radio thread; the callbacks complete it from a
     * binder thread.
     */
    private static Object gatt(String operation, JSONObject args, long attempt) throws Exception {
        Session link = session;
        if (link == null || link.attempt != attempt) throw new Failure("cancelled");
        UUID characteristic = uuid(args.getString("uuid"));
        try {
            switch (operation) {
                case "bleRead":
                    return JSONObject.quote(Base64.encodeToString(link.read(characteristic), Base64.NO_WRAP));
                case "bleWrite":
                    link.write(characteristic, Base64.decode(args.getString("value"), Base64.DEFAULT));
                    return JSONObject.NULL;
                case "bleSubscribe": link.subscribe(characteristic); return JSONObject.NULL;
                case "bleWaitNotify":
                    return link.awaitNotify(characteristic, (byte) args.getInt("value"), args.getLong("timeout_ms"));
                case "bleUnsubscribe": link.unsubscribe(characteristic); return JSONObject.NULL;
                default: throw new Failure("connection-lost");
            }
        } catch (Exception error) {
            String name = errorName(error);
            // A cancel aborted the operation, which the stack may still hold:
            // the teardown takes the camera back over a new link.
            if (name.equals("cancelled")) link.close();
            // The camera dropped the link: a camera woken from off drops it
            // while it starts. Rust retries this once, as a transient drop,
            // before asking to pair.
            if (name.equals("connection-lost") && link.droppedWithin(LINK_LOSS_WAIT_MS))
                throw new Failure("ble-disconnected");
            throw error;
        }
    }

    /** A setup failed after the link came up: drop it and scan again. A cancel still tears the camera down. */
    private static void closeLink() {
        Session link = session;
        if (link != null) link.close();
        if (wantsScan) startScan();
    }

    /**
     * Connect and discover services. A failed connect is tried again, up to
     * `attempts` in all; a connect that times out after `connect_timeout_ms`
     * only `timeout_retries` times, because it means the camera is asleep or
     * out of range. Every other failure ends setup at once; the shared Rust
     * flow owns the retries across setups.
     */
    private static Session connectWithRetries(BluetoothDevice device, JSONObject args, long attempt) throws Exception {
        long connectTimeoutMs = args.getLong("connect_timeout_ms");
        int maxTimeoutRetries = args.getInt("timeout_retries");
        int attempts = args.getInt("attempts");
        long retryDelayMs = args.getLong("retry_delay_ms");
        long gattTimeoutMs = args.getLong("gatt_timeout_ms");
        int timeoutRetries = 0;
        for (int round = 1; ; round++) {
            checkAttempt(attempt);
            if (session != null) session.close();
            Session link = new Session(device, attempt, connectTimeoutMs);
            session = link;
            try {
                link.connect();
                link.timeoutMs = gattTimeoutMs;
                link.exchangeMtu();
                link.discover();
                return link;
            } catch (Exception error) {
                link.close();
                checkAttempt(attempt);
                String name = errorName(error);
                boolean timeoutRetry = name.equals("ble-timeout") && timeoutRetries < maxTimeoutRetries;
                if ((!name.equals("ble-connect-failed") && !timeoutRetry) || round == attempts) {
                    // A drop after the link came up is a transient drop or a lost pairing.
                    if (link.disconnected && name.equals("connection-lost")) throw new Failure("ble-disconnected");
                    throw error;
                }
                if (timeoutRetry) timeoutRetries++;
                pause(retryDelayMs, attempt);
            }
        }
    }

    /**
     * Local network access as Android 17 reports it. Below Android 17, or for
     * an app that targets less, INTERNET implies LAN access and nothing is
     * requested. A permission missing from the manifest is a denial no dialog
     * can lift; a request that gets no answer within `request_ms` is unknown.
     */
    @SuppressWarnings("deprecation")
    private static String localNetworkAccess(JSONObject args, long attempt) throws Exception {
        Activity host = activity;
        if (host == null) return "unknown";
        if (Build.VERSION.SDK_INT < LOCAL_NETWORK_API
                || host.getApplicationInfo().targetSdkVersion < LOCAL_NETWORK_API) return "granted";
        if (granted(LOCAL_NETWORK)) return "granted";
        String[] declared;
        try {
            declared = host.getPackageManager().getPackageInfo(host.getPackageName(),
                    PackageManager.GET_PERMISSIONS).requestedPermissions;
        } catch (PackageManager.NameNotFoundException error) { declared = null; }
        if (declared == null || !Arrays.asList(declared).contains(LOCAL_NETWORK)) return "denied";
        Boolean answer;
        try { answer = requestPermission(LOCAL_NETWORK, attempt, args.getLong("request_ms")); }
        catch (TimeoutException error) { return "unknown"; }
        return answer == null ? "unknown" : answer ? "granted" : "denied";
    }

    /** Ask for one permission: true, false, or null when the dialog closed without an answer. */
    private static Boolean requestPermission(String permission, long attempt, long timeoutMs) throws Exception {
        CompletableFuture<Boolean> answer = new CompletableFuture<>();
        permissionAnswer = answer;
        MAIN.post(() -> {
            Activity host = activity;
            if (host != null && attempt == generation) host.requestPermissions(new String[]{permission}, SINGLE_PERMISSION);
            else answer.complete(null);
        });
        try { return answer.get(timeoutMs, TimeUnit.MILLISECONDS); }
        finally { if (permissionAnswer == answer) permissionAnswer = null; }
    }

    /** This app's details page, where its permissions are granted. */
    private static void openSettings() throws Failure {
        Activity host = activity;
        if (host == null) throw new Failure("cancelled");
        Intent intent = new Intent(android.provider.Settings.ACTION_APPLICATION_DETAILS_SETTINGS,
                Uri.fromParts("package", host.getPackageName(), null));
        host.runOnUiThread(() -> host.startActivity(intent));
    }

    private static void checkAttempt(long attempt) throws Failure {
        if (attempt != generation || activity == null) throw new Failure("cancelled");
    }

    private static void pause(long milliseconds, long attempt) throws Exception {
        long deadline = SystemClock.elapsedRealtime() + milliseconds;
        while (SystemClock.elapsedRealtime() < deadline) {
            checkAttempt(attempt);
            Thread.sleep(Math.min(250, Math.max(1, deadline - SystemClock.elapsedRealtime())));
        }
        checkAttempt(attempt);
    }

    /** A failure named by its stable code, as Rust's LinkError::code reads it. */
    private static final class Failure extends Exception {
        private static final long serialVersionUID = 1L;
        Failure(String message) { super(message); }
    }

    private static final class Result {
        final int status;
        final byte[] data;
        Result(int status, byte[] data) { this.status = status; this.data = data; }
    }

    private static final class Notified {
        final UUID characteristic;
        final byte[] value;
        Notified(UUID characteristic, byte[] value) { this.characteristic = characteristic; this.value = value; }
    }

    /** One outstanding GATT operation; callbacks never block the Android binder thread. */
    private static final class Session extends BluetoothGattCallback {
        final BluetoothDevice device;
        /** The attempt that owns this link; a cancel teardown adopts it. */
        volatile long attempt;
        /** Notifications since the last write, queued from the binder thread. */
        final BlockingQueue<Notified> notified = new LinkedBlockingQueue<>();
        volatile BluetoothGatt gatt;
        volatile CompletableFuture<Result> pending;
        volatile UUID expected;
        volatile String operation;
        /** The deadline of the next operation. */
        volatile long timeoutMs;
        volatile boolean closed;
        volatile boolean connected;
        volatile boolean disconnected;
        Session(BluetoothDevice device, long attempt, long timeoutMs) {
            this.device = device; this.attempt = attempt; this.timeoutMs = timeoutMs;
        }
        void begin(String kind, UUID uuid) throws Failure {
            checkAttempt(attempt);
            if (closed) throw new Failure("connection-lost");
            operation = kind; expected = uuid; pending = new CompletableFuture<>();
        }
        Result await() throws Exception {
            try { return pending.get(timeoutMs, TimeUnit.MILLISECONDS); }
            catch (TimeoutException error) {
                // Android may hold the encrypted read while its pairing dialog is open.
                if (operation.equals("read") && device.getBondState() == BluetoothDevice.BOND_BONDING) {
                    try { return pending.get(Math.max(1, PAIRING_WAIT_MS - timeoutMs), TimeUnit.MILLISECONDS); }
                    catch (TimeoutException pairingTimeout) { close(); throw new Failure("ble-timeout"); }
                }
                close(); throw new Failure("ble-timeout");
            }
        }
        void deliver(String kind, UUID uuid, int status, byte[] bytes) {
            CompletableFuture<Result> waiting = pending;
            if (!closed && waiting != null && kind.equals(operation) && Objects.equals(uuid, expected))
                waiting.complete(new Result(status, bytes));
        }
        void success(Result result) throws Failure {
            if (result.status != BluetoothGatt.GATT_SUCCESS) throw failed(result.status);
        }
        /** An operation the camera or the stack failed with `status`. */
        Failure failed(int status) {
            android.util.Log.i(TAG, "GATT " + operation + " failed: status " + status);
            return new Failure("connection-lost");
        }
        /** Whether the link reports a drop within `timeoutMs`. */
        boolean droppedWithin(long timeoutMs) throws Exception {
            long deadline = SystemClock.elapsedRealtime() + timeoutMs;
            while (!disconnected && !closed && SystemClock.elapsedRealtime() < deadline) {
                checkAttempt(attempt);
                Thread.sleep(50);
            }
            return disconnected;
        }
        void connect() throws Exception {
            begin("connect", null);
            gatt = device.connectGatt(activity, false, this, BluetoothDevice.TRANSPORT_LE,
                    BluetoothDevice.PHY_LE_1M_MASK);
            if (gatt == null) throw new Failure("ble-connect-failed");
            if (await().status != BluetoothGatt.GATT_SUCCESS) throw new Failure("ble-connect-failed");
        }
        /** Ask for a larger MTU before discovery; a stack that will not ask, or a refusal, keeps the default. */
        void exchangeMtu() throws Exception {
            begin("mtu", null);
            if (!gatt.requestMtu(REQUESTED_MTU)) return;
            await();
        }
        void discover() throws Exception {
            begin("discover", null);
            if (!gatt.discoverServices()) throw new Failure("connection-lost");
            success(await());
        }
        /**
         * Subscribe to Camera Power and read it once, before the setup's
         * first read. Best effort: a camera without it, or one that refuses
         * either operation, goes on to the setup. A timeout closes the link
         * as any other operation's does.
         */
        void watchPower(UUID uuid) throws Exception {
            BluetoothGattCharacteristic value;
            try { value = characteristic(uuid); }
            catch (Failure missing) { return; }
            try { subscribe(uuid); }
            catch (Exception refused) {
                if (!errorName(refused).equals("connection-lost") || disconnected) throw refused;
                android.util.Log.i(TAG, "Camera Power subscription failed");
            }
            begin("read", uuid);
            if (!gatt.readCharacteristic(value)) throw new Failure("connection-lost");
            if (await().status != BluetoothGatt.GATT_SUCCESS) android.util.Log.i(TAG, "Camera Power read failed");
        }
        BluetoothGattCharacteristic characteristic(UUID uuid) throws Failure {
            if (gatt != null) for (BluetoothGattService service : gatt.getServices()) {
                BluetoothGattCharacteristic value = service.getCharacteristic(uuid);
                if (value != null) return value;
            }
            throw new Failure("ble-pairing-required");
        }
        byte[] read(UUID uuid) throws Exception {
            BluetoothGattCharacteristic value = characteristic(uuid);
            for (int retry = 0; retry < 2; retry++) {
                begin("read", uuid);
                if (!gatt.readCharacteristic(value)) throw new Failure("connection-lost");
                Result result = await();
                if (result.status == BluetoothGatt.GATT_SUCCESS) return result.data;
                if (result.status != BluetoothGatt.GATT_INSUFFICIENT_AUTHENTICATION
                        && result.status != BluetoothGatt.GATT_INSUFFICIENT_ENCRYPTION
                        && result.status != 137) throw failed(result.status);
                // The camera refused the read for want of pairing. Wait for one
                // system pairing and read once more; any other outcome is an
                // authentication failure the shared flow retries.
                if (retry != 0) throw new Failure("ble-authentication");
                int bond = device.getBondState();
                // A bond the camera no longer honours cannot be repaired from here.
                if (bond == BluetoothDevice.BOND_BONDED
                        || (bond == BluetoothDevice.BOND_NONE && !device.createBond()))
                    throw new Failure("ble-authentication");
                long deadline = SystemClock.elapsedRealtime() + PAIRING_WAIT_MS;
                long bondingGrace = SystemClock.elapsedRealtime() + 2000;
                do {
                    checkAttempt(attempt);
                    Thread.sleep(250);
                    if (device.getBondState() == BluetoothDevice.BOND_BONDED) break;
                    if (device.getBondState() == BluetoothDevice.BOND_NONE
                            && SystemClock.elapsedRealtime() >= bondingGrace) throw new Failure("ble-authentication");
                } while (SystemClock.elapsedRealtime() < deadline);
                if (device.getBondState() != BluetoothDevice.BOND_BONDED) throw new Failure("ble-timeout");
            }
            throw new Failure("ble-authentication");
        }
        @SuppressWarnings("deprecation")
        void write(UUID uuid, byte[] bytes) throws Exception {
            BluetoothGattCharacteristic value = characteristic(uuid);
            begin("write", uuid);
            // Drop older notifications; one that arrives before the write
            // response still answers this write.
            notified.clear();
            boolean accepted;
            if (Build.VERSION.SDK_INT >= 33) accepted = gatt.writeCharacteristic(value, bytes,
                    BluetoothGattCharacteristic.WRITE_TYPE_DEFAULT) == BluetoothStatusCodes.SUCCESS;
            else {
                value.setWriteType(BluetoothGattCharacteristic.WRITE_TYPE_DEFAULT);
                value.setValue(bytes);
                accepted = gatt.writeCharacteristic(value);
            }
            if (!accepted) throw new Failure("connection-lost");
            success(await());
        }
        @SuppressWarnings("deprecation")
        void subscribe(UUID uuid) throws Exception {
            BluetoothGattCharacteristic value = characteristic(uuid);
            if (!gatt.setCharacteristicNotification(value, true)) throw new Failure("connection-lost");
            BluetoothGattDescriptor descriptor = value.getDescriptor(CCCD);
            if (descriptor == null) throw new Failure("connection-lost");
            begin("descriptor", CCCD);
            byte[] bytes = BluetoothGattDescriptor.ENABLE_NOTIFICATION_VALUE;
            boolean accepted;
            if (Build.VERSION.SDK_INT >= 33) accepted = gatt.writeDescriptor(descriptor, bytes) == BluetoothStatusCodes.SUCCESS;
            else { descriptor.setValue(bytes); accepted = gatt.writeDescriptor(descriptor); }
            if (!accepted) throw new Failure("connection-lost");
            success(await());
        }
        /** Whether `uuid` notified a value that starts with `first` since the last write, waiting up to timeoutMs. */
        boolean awaitNotify(UUID uuid, byte first, long timeoutMs) throws Exception {
            checkAttempt(attempt);
            long deadline = SystemClock.elapsedRealtime() + timeoutMs;
            for (long left = timeoutMs; left > 0; left = deadline - SystemClock.elapsedRealtime()) {
                Notified next = notified.poll(left, TimeUnit.MILLISECONDS);
                if (next == null) break;
                if (next.characteristic.equals(uuid) && next.value.length > 0 && next.value[0] == first) return true;
            }
            return false;
        }
        /**
         * Stop delivering notifications of `uuid`. Only local: a descriptor
         * write left unanswered would hold the next GATT operation. What the
         * camera still notifies is dropped here.
         */
        void unsubscribe(UUID uuid) throws Exception {
            BluetoothGatt current = gatt;
            if (closed || current == null) return;
            current.setCharacteristicNotification(characteristic(uuid), false);
        }
        /** Fail the operation in flight but keep the link, for a teardown that still needs it. */
        void abort() {
            CompletableFuture<Result> waiting = pending;
            if (waiting != null) waiting.completeExceptionally(new Failure("cancelled"));
        }
        void close() {
            closed = true;
            CompletableFuture<Result> waiting = pending;
            if (waiting != null) waiting.completeExceptionally(new Failure("connection-lost"));
            BluetoothGatt old = gatt;
            gatt = null;
            if (old != null) {
                try { old.disconnect(); old.close(); } catch (SecurityException ignored) { }
            }
        }
        @Override public void onConnectionStateChange(BluetoothGatt source, int status, int state) {
            if (closed) return;
            if (state == BluetoothProfile.STATE_CONNECTED) {
                if (status == BluetoothGatt.GATT_SUCCESS) connected = true;
                disconnected = false;
                deliver("connect", null, status, null);
            } else if (state == BluetoothProfile.STATE_DISCONNECTED) {
                disconnected = true;
                CompletableFuture<Result> waiting = pending;
                // A connect the stack ends (status 133 and the like) failed; any
                // later drop loses the link.
                if (waiting != null) waiting.completeExceptionally(new Failure(
                        "connect".equals(operation) ? "ble-connect-failed" : "connection-lost"));
                event("disconnected", JSONObject.quote(device.getAddress()));
            }
        }
        @Override public void onMtuChanged(BluetoothGatt source, int mtu, int status) { deliver("mtu", null, status, null); }
        @Override public void onServicesDiscovered(BluetoothGatt source, int status) { deliver("discover", null, status, null); }
        @Override public void onCharacteristicRead(BluetoothGatt source, BluetoothGattCharacteristic value, byte[] bytes, int status) {
            deliver("read", value.getUuid(), status, bytes.clone());
        }
        @Override @SuppressWarnings("deprecation")
        public void onCharacteristicRead(BluetoothGatt source, BluetoothGattCharacteristic value, int status) {
            if (Build.VERSION.SDK_INT < 33) {
                byte[] bytes = value.getValue();
                deliver("read", value.getUuid(), status, bytes == null ? new byte[0] : bytes.clone());
            }
        }
        @Override public void onCharacteristicWrite(BluetoothGatt source, BluetoothGattCharacteristic value, int status) {
            deliver("write", value.getUuid(), status, null);
        }
        @Override public void onDescriptorWrite(BluetoothGatt source, BluetoothGattDescriptor value, int status) {
            deliver("descriptor", value.getUuid(), status, null);
        }
        @Override public void onCharacteristicChanged(BluetoothGatt source, BluetoothGattCharacteristic value, byte[] bytes) {
            if (!closed && bytes != null) notified.offer(new Notified(value.getUuid(), bytes.clone()));
        }
        @Override @SuppressWarnings("deprecation")
        public void onCharacteristicChanged(BluetoothGatt source, BluetoothGattCharacteristic value) {
            if (Build.VERSION.SDK_INT < 33) onCharacteristicChanged(source, value, value.getValue());
        }
    }

    /**
     * Join the camera access point through a network request. Every failure
     * the camera may still disprove over HTTP is a soft "wifi-join-failed" or
     * "wifi-join-timeout": Android reports a declined system dialog and a camera
     * network it cannot find through the same onUnavailable. Camera traffic
     * is routed to the joined network per request (see http), so the process
     * stays on the default network and internet downloads keep working.
     */
    private static void join(JSONObject args, long attempt) throws Exception {
        if (Build.VERSION.SDK_INT < 29) throw new Failure("wifi-join-failed");
        String permission = Build.VERSION.SDK_INT >= 33 ? Manifest.permission.NEARBY_WIFI_DEVICES
                : Manifest.permission.ACCESS_FINE_LOCATION;
        if (!granted(permission) && !Boolean.TRUE.equals(
                requestPermission(permission, attempt, args.getLong("permission_timeout_ms")))) {
            checkAttempt(attempt);
            throw new Failure("wifi-join-denied");
        }
        checkAttempt(attempt);
        ConnectivityManager manager = activity.getSystemService(ConnectivityManager.class);
        if (args.optBoolean("force")) reassociate(manager, args, attempt);
        String ssid = args.getString("ssid");
        CompletableFuture<Network> ready = new CompletableFuture<>();
        joining = ready;
        WifiNetworkSpecifier specifier = new WifiNetworkSpecifier.Builder().setSsid(ssid)
                .setWpa2Passphrase(args.getString("passphrase")).build();
        NetworkRequest request = new NetworkRequest.Builder().addTransportType(NetworkCapabilities.TRANSPORT_WIFI)
                .removeCapability(NetworkCapabilities.NET_CAPABILITY_INTERNET).setNetworkSpecifier(specifier).build();
        ConnectivityManager.NetworkCallback callback = new ConnectivityManager.NetworkCallback() {
            @Override public void onAvailable(Network network) {
                synchronized (CameraBridge.class) {
                    if (attempt == generation && networkCallback == this) {
                        cameraNetwork = network; ready.complete(network);
                    }
                }
            }
            // The user declined the system dialog, or the camera network was not found.
            @Override public void onUnavailable() { fail(null); }
            // Losing the camera network ends the link, during the join or after it.
            @Override public void onLost(Network network) { fail(network); }
            private void fail(Network lost) {
                boolean established;
                synchronized (CameraBridge.class) {
                    if (networkCallback != this) return;
                    established = lost != null && lost.equals(cameraNetwork);
                    releaseNetwork();
                }
                ready.completeExceptionally(new Failure("wifi-join-failed"));
                // Tell Rust at once: camera requests have no route from now on.
                if (established) event("networkLost", "true");
            }
        };
        synchronized (CameraBridge.class) {
            releaseNetwork();
            networkCallback = callback;
            manager.requestNetwork(request, callback);
        }
        try { awaitJoin(ready, args.getLong("join_timeout_ms"), attempt); checkAttempt(attempt); }
        catch (Exception error) {
            synchronized (CameraBridge.class) {
                if (networkCallback == callback) releaseNetwork();
            }
            if (error instanceof TimeoutException) throw new Failure("wifi-join-timeout");
            throw error;
        } finally { if (joining == ready) joining = null; }
    }

    /**
     * Wait for the camera network for `timeoutMs` of foreground time: the
     * system activity that searches for the network and asks the user covers
     * the app, and that time does not count.
     * While the system dialog covers the app, the wait does not count down.
     */
    private static void awaitJoin(CompletableFuture<Network> ready, long timeoutMs, long attempt) throws Exception {
        long counted = 0;
        long last = SystemClock.elapsedRealtime();
        while (true) {
            try { ready.get(JOIN_POLL_MS, TimeUnit.MILLISECONDS); return; }
            catch (TimeoutException ignored) { /* Still joining. */ }
            checkAttempt(attempt);
            long now = SystemClock.elapsedRealtime();
            if (resumed) counted += now - last;
            last = now;
            if (counted >= timeoutMs) throw new TimeoutException();
        }
    }

    /**
     * Forced reassociation: drop the camera network, wait until the system
     * has let it go, then let the caller join again. A network that does not
     * go away in time is a soft failure; joining over it would reuse the
     * route that never reached the camera.
     */
    private static void reassociate(ConnectivityManager manager, JSONObject args, long attempt) throws Exception {
        Network previous;
        synchronized (CameraBridge.class) {
            previous = cameraNetwork;
            releaseNetwork();
        }
        long deadline = SystemClock.elapsedRealtime() + args.getLong("settle_timeout_ms");
        pause(args.getLong("settle_min_ms"), attempt);
        while (previous != null && manager.getNetworkCapabilities(previous) != null) {
            if (SystemClock.elapsedRealtime() >= deadline) throw new Failure("wifi-join-failed");
            pause(args.getLong("settle_poll_ms"), attempt);
        }
    }

    private static synchronized void releaseNetwork() {
        ConnectivityManager.NetworkCallback callback = networkCallback;
        networkCallback = null;
        cameraNetwork = null;
        if (callback != null && activity != null) {
            try { activity.getSystemService(ConnectivityManager.class).unregisterNetworkCallback(callback); }
            catch (IllegalArgumentException ignored) { /* The system already dropped the request. */ }
        }
    }

    /**
     * Whether the phone's default network reaches the Internet over Wi-Fi
     * that is not metered. The camera network never counts: the app
     * requests it beside the default network, and it has no Internet.
     */
    public static boolean internetOnWifi() {
        Activity host = activity;
        if (host == null) return false;
        ConnectivityManager manager = host.getSystemService(ConnectivityManager.class);
        if (manager == null) return false;
        Network network = manager.getActiveNetwork();
        if (network == null) return false;
        NetworkCapabilities capabilities = manager.getNetworkCapabilities(network);
        return capabilities != null
                && capabilities.hasTransport(NetworkCapabilities.TRANSPORT_WIFI)
                && capabilities.hasCapability(NetworkCapabilities.NET_CAPABILITY_VALIDATED)
                && capabilities.hasCapability(NetworkCapabilities.NET_CAPABILITY_NOT_METERED);
    }

    /**
     * The address camera traffic leaves from: the camera network's own
     * link properties while the app holds it, else the active network's.
     * Only a Wi-Fi network counts; the interface list cannot tell which
     * Wi-Fi interface carries the camera when the phone keeps two.
     */
    private static JSONObject networkSnapshot() throws JSONException {
        JSONObject result = new JSONObject().put("wifi", false).put("address", JSONObject.NULL);
        Activity host = activity;
        if (host == null) return result;
        ConnectivityManager manager = host.getSystemService(ConnectivityManager.class);
        if (manager == null) return result;
        Network network = cameraNetwork;
        if (network == null) network = manager.getActiveNetwork();
        if (network == null) return result;
        NetworkCapabilities capabilities = manager.getNetworkCapabilities(network);
        if (capabilities == null || !capabilities.hasTransport(NetworkCapabilities.TRANSPORT_WIFI)) return result;
        result.put("wifi", true);
        LinkProperties properties = manager.getLinkProperties(network);
        if (properties != null) for (LinkAddress link : properties.getLinkAddresses()) {
            if (link.getAddress() instanceof Inet4Address) {
                result.put("address", link.getAddress().getHostAddress());
                break;
            }
        }
        return result;
    }

    /** Routes a socket that Rust opened over the camera network, as {@link #http} does. */
    public static void bindSocket(int fd) throws IOException {
        Network network = cameraNetwork;
        if (network == null) return;
        // The duplicate refers to the same socket; closing it leaves Rust's descriptor open.
        try (ParcelFileDescriptor socket = ParcelFileDescriptor.fromFd(fd)) {
            network.bindSocket(socket.getFileDescriptor());
        }
    }

    private static JSONObject http(long id, JSONObject args) throws Exception {
        URL url = new URL(args.getString("url"));
        if (!url.getProtocol().equals("http") && !url.getProtocol().equals("https")) throw new IOException("Unsupported protocol");
        Network network = cameraNetwork;
        HttpURLConnection connection = (HttpURLConnection) (network == null ? url.openConnection() : network.openConnection(url));
        requests.put(id, connection);
        try {
            if (cancelledRequests.contains(id)) throw new Failure("cancelled");
            int timeout = Math.max(1, Math.min(180000, args.optInt("timeout_ms", 30000)));
            connection.setConnectTimeout(Math.min(3000, timeout));
            connection.setReadTimeout(timeout);
            connection.setInstanceFollowRedirects(false);
            String method = args.getString("method");
            connection.setRequestMethod(method);
            JSONObject headers = args.optJSONObject("headers");
            if (headers != null) for (Iterator<String> keys = headers.keys(); keys.hasNext();) {
                String key = keys.next(); connection.setRequestProperty(key, headers.getString(key));
            }
            if (args.has("body") && !args.isNull("body")
                    && (!args.getString("body").isEmpty() || method.equals("PUT") || method.equals("POST"))) {
                byte[] body = Base64.decode(args.getString("body"), Base64.DEFAULT);
                connection.setDoOutput(true);
                connection.setFixedLengthStreamingMode(body.length);
                try (OutputStream output = connection.getOutputStream()) { output.write(body); }
            }
            int status = connection.getResponseCode();
            JSONObject responseHeaders = new JSONObject();
            for (Map.Entry<String, List<String>> header : connection.getHeaderFields().entrySet())
                if (header.getKey() != null) responseHeaders.put(header.getKey(), String.join(", ", header.getValue()));
            InputStream input = status >= 400 ? connection.getErrorStream() : connection.getInputStream();
            ByteArrayOutputStream bytes = new ByteArrayOutputStream();
            if (input != null) try (InputStream stream = input) {
                byte[] buffer = new byte[16384];
                for (int count; (count = stream.read(buffer)) != -1;) {
                    if (bytes.size() + count > 16 * 1024 * 1024) throw new IOException("Camera response too large");
                    bytes.write(buffer, 0, count);
                }
            }
            return new JSONObject().put("status", status).put("headers", responseHeaders)
                    .put("body", Base64.encodeToString(bytes.toByteArray(), Base64.NO_WRAP));
        } finally { requests.remove(id); connection.disconnect(); }
    }

    /** The attempt succeeded: scanning resumes if the app still wants results. */
    private static void finish() {
        connecting = false;
        if (wantsScan) startScan();
    }

    /**
     * The camera session ended: drop the Bluetooth link the connect kept, so
     * the camera advertises again. A camera on an open link does not
     * advertise, and the nearby watch would never see it power on. The
     * access point and the camera network stay as they are.
     */
    private static void releaseLink() {
        if (connecting) return;
        Session old = session;
        session = null;
        if (old != null) old.close();
        if (wantsScan) startScan();
    }

    /**
     * End the current attempt. With `teardown`, a camera the attempt reached
     * over Bluetooth is told to close its access point (`networkType` 0)
     * before the link drops.
     */
    private static void cancel(boolean teardown, UUID networkType) {
        generation++;
        connecting = false;
        Session old = session;
        session = null;
        if (old != null) {
            if (teardown && networkType != null && old.connected) {
                // A setup operation still running fails and closes the link;
                // the teardown then takes it back.
                old.abort();
                long owner = generation;
                RADIO.execute(() -> stopAccessPoint(old, owner, networkType));
            } else old.close();
        }
        CompletableFuture<Network> pendingJoin = joining;
        if (pendingJoin != null) pendingJoin.completeExceptionally(new Failure("cancelled"));
        CompletableFuture<Boolean> pendingPermission = permissionAnswer;
        if (pendingPermission != null) pendingPermission.completeExceptionally(new Failure("cancelled"));
        releaseNetwork();
        if (wantsScan) startScan();
    }

    /**
     * Write NETWORK_TYPE 0 so the camera closes its access point, then drop
     * the link. Best effort and bounded: a dropped link is taken back within
     * TEARDOWN_RECONNECT_TIMEOUT_MS and the write gets TEARDOWN_COMMAND_TIMEOUT_MS.
     * Runs on the radio thread, so the next attempt's setup waits for it.
     */
    private static void stopAccessPoint(Session old, long owner, UUID networkType) {
        Session link = old;
        try {
            // A later cancel or shutdown owns the camera now.
            if (owner != generation) return;
            if (link.closed || link.disconnected || link.gatt == null) {
                link.close();
                link = new Session(old.device, owner, TEARDOWN_RECONNECT_TIMEOUT_MS);
                long deadline = SystemClock.elapsedRealtime() + TEARDOWN_RECONNECT_TIMEOUT_MS;
                link.connect();
                link.timeoutMs = Math.max(1, deadline - SystemClock.elapsedRealtime());
                link.discover();
            } else {
                link.attempt = owner;
            }
            link.timeoutMs = TEARDOWN_COMMAND_TIMEOUT_MS;
            link.write(networkType, new byte[]{0});
        } catch (Exception ignored) {
            // Best effort: the attempt is already over.
        } finally {
            link.close();
            old.close();
        }
    }

    /**
     * The user disconnects or turns the camera off: write 0 to `characteristic`,
     * NETWORK_TYPE so it closes its access point or CAMERA_POWER so it turns off. Uses the
     * current link when it is up, otherwise connects once, bounded like a
     * teardown. A power off may drop the link before the write is answered.
     */
    private static void endSession(JSONObject args, long attempt) throws Exception {
        if (!radioPermissions()) throw new Failure("bluetooth-unavailable");
        BluetoothAdapter adapter = adapter();
        if (adapter == null || !adapter.isEnabled()) throw new Failure("bluetooth-unavailable");
        BluetoothDevice device;
        try { device = adapter.getRemoteDevice(args.getString("id")); }
        catch (IllegalArgumentException error) { throw new Failure("not-nearby"); }
        UUID characteristic = uuid(args.getString("characteristic"));
        Session current = session;
        boolean reuse = current != null && !current.closed && !current.disconnected && current.gatt != null
                && current.device.getAddress().equalsIgnoreCase(device.getAddress());
        Session link = reuse ? current : new Session(device, attempt, TEARDOWN_RECONNECT_TIMEOUT_MS);
        try {
            if (!reuse) {
                long deadline = SystemClock.elapsedRealtime() + TEARDOWN_RECONNECT_TIMEOUT_MS;
                link.connect();
                link.timeoutMs = Math.max(1, deadline - SystemClock.elapsedRealtime());
                link.discover();
            }
            link.timeoutMs = TEARDOWN_COMMAND_TIMEOUT_MS;
            link.write(characteristic, new byte[]{0});
        } finally {
            if (!reuse) link.close();
        }
    }

    public static void shutdown() {
        if (receiverContext != null) {
            receiverContext.unregisterReceiver(ADAPTER_STATE);
            receiverContext = null;
        }
        wantsScan = false;
        requestingPermissions = false;
        stopScan();
        cancel(false, null);
        synchronized (activeRequests) { cancelledRequests.addAll(activeRequests); }
        for (HttpURLConnection request : requests.values()) request.disconnect();
        activity = null;
    }
}
