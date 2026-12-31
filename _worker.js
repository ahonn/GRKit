var DOCS_SITE_PAGES = ["docs", ...[
	{
		slug: "install",
		group: "start"
	},
	{
		slug: "update",
		group: "start"
	},
	{
		slug: "app",
		group: "start"
	},
	{
		slug: "grk-not-showing",
		group: "fix"
	},
	{
		slug: "write-errors",
		group: "fix"
	},
	{
		slug: "app-connection",
		group: "fix"
	},
	{
		slug: "recovery",
		group: "fix"
	},
	{
		slug: "faq",
		group: "fix"
	},
	{
		slug: "report",
		group: "fix"
	},
	{
		slug: "cameras",
		group: "cameras"
	},
	{
		slug: "fast-start",
		group: "cameras"
	},
	{
		slug: "firmware-dump",
		group: "cameras"
	},
	{
		slug: "film-look",
		group: "features"
	},
	{
		slug: "partial-color",
		group: "features"
	},
	{
		slug: "luts",
		group: "features"
	},
	{
		slug: "composition",
		group: "features"
	},
	{
		slug: "effects",
		group: "features"
	},
	{
		slug: "date-imprint",
		group: "features"
	},
	{
		slug: "glow",
		group: "features"
	},
	{
		slug: "border",
		group: "features"
	},
	{
		slug: "grain",
		group: "features"
	},
	{
		slug: "recipes",
		group: "features"
	},
	{
		slug: "flash",
		group: "features"
	},
	{
		slug: "wireless-transfer",
		group: "features"
	},
	{
		slug: "mode-dial",
		group: "features"
	},
	{
		slug: "raw",
		group: "features"
	},
	{
		slug: "settings",
		group: "features"
	},
	{
		slug: "screen-icons",
		group: "features"
	}
].map((page) => `docs/${page.slug}`)];
//#endregion
//#region src/generated/lookSlugs.ts
/** The page names of the film looks. */
var LOOK_SLUGS = [
	"aerocolor-iv",
	"astia-100f",
	"delta-100",
	"double-x-5222",
	"ektachrome-e100",
	"ektar-100",
	"eterna-500t",
	"fuji-160c",
	"fujicolor-c200",
	"gold-200",
	"hp5-plus-400",
	"instax",
	"kodachrome-64",
	"neopan-acros",
	"portra-160",
	"portra-160-vc",
	"portra-400",
	"portra-800",
	"portra-800-push-1",
	"portra-800-push-2",
	"precisa-100",
	"pro-400h",
	"provia-100f",
	"superia-400",
	"t-max-400",
	"tri-x-400",
	"tri-x-400-red",
	"ultramax-400",
	"velvia-100",
	"verita-200d",
	"vision3-200t",
	"vision3-250d",
	"vision3-500t",
	"vision3-50d",
	"vista-200",
	"xp2-super"
];
//#endregion
//#region src/lookPages.ts
/**
* The presets (`generated/recipes.ts`) that have a page. A preset of another author gets one only
* after somebody read its source page and found nothing there against publishing the settings.
*/
var RECIPE_PAGES = [
	"cinestill-800t",
	"cotton-color-400",
	"candy-color-400",
	"lanzarote",
	"dante-sisofo-street-bw"
];
var LOOK_SITE_PAGES = [
	"looks",
	...LOOK_SLUGS.map((slug) => `looks/${slug}`),
	"recipes",
	...RECIPE_PAGES.map((id) => `recipes/${id}`)
];
//#endregion
//#region src/languagePage.ts
/** The address of each language page. English is the root page, which other visitors also get. */
var LANGUAGE_PATHS = {
	en: "/",
	"zh-Hans": "/zh-hans/",
	"zh-Hant": "/zh-hant/",
	ja: "/ja/",
	ko: "/ko/",
	es: "/es/",
	th: "/th/"
};
/** The cookie that keeps the language that the visitor chose. The edge worker reads it. */
var LANGUAGE_COOKIE = "grkit_language";
var CODES = Object.keys(LANGUAGE_PATHS);
function isLanguage(value) {
	return CODES.some((code) => code === value);
}
[...LOOK_SITE_PAGES, ...DOCS_SITE_PAGES];
/** Countries where Traditional Chinese is the usual script. */
var TRADITIONAL = /* @__PURE__ */ new Set([
	"TW",
	"HK",
	"MO"
]);
/**
* Maps language tags, most preferred first, to a supported language. Traditional script wins
* for TW, HK, and MO. A bare `zh` takes the script of `country` when the caller knows it.
*/
function matchLanguage(tags, country) {
	for (const tag of tags) {
		const lower = tag.toLowerCase();
		if (lower === "zh" || lower.startsWith("zh-")) {
			if (/hant|-(tw|hk|mo)\b/.test(lower)) return "zh-Hant";
			if (/hans|-(cn|sg|my)\b/.test(lower)) return "zh-Hans";
			return country && TRADITIONAL.has(country) ? "zh-Hant" : "zh-Hans";
		}
		if (lower === "ja" || lower.startsWith("ja-")) return "ja";
		if (lower === "ko" || lower.startsWith("ko-")) return "ko";
		if (lower === "es" || lower.startsWith("es-")) return "es";
		if (lower === "th" || lower.startsWith("th-")) return "th";
		if (lower === "en" || lower.startsWith("en-")) return "en";
	}
	return "en";
}
/** The tags of an Accept-Language header, most preferred first, without `*` and q=0 entries. */
function acceptedLanguages(header) {
	return header.split(",").map((part, index) => {
		const [tag = "", ...params] = part.split(";").map((item) => item.trim());
		const q = params.find((param) => param.startsWith("q="));
		const quality = q === void 0 ? 1 : Number(q.slice(2));
		return {
			tag,
			quality: Number.isFinite(quality) ? quality : 0,
			index
		};
	}).filter((item) => item.tag !== "" && item.tag !== "*" && item.quality > 0).sort((a, b) => b.quality - a.quality || a.index - b.index).map((item) => item.tag);
}
/** The value of the cookie `name` in a Cookie header or `document.cookie`. */
function cookieValue(cookies, name) {
	for (const part of cookies.split(";")) {
		const [key, ...value] = part.trim().split("=");
		if (key === name) return value.join("=");
	}
	return null;
}
/** The language of the countries where most visitors read it. */
var COUNTRY_LANGUAGES = {
	CN: "zh-Hans",
	TW: "zh-Hant",
	HK: "zh-Hant",
	MO: "zh-Hant",
	JP: "ja",
	KR: "ko"
};
/**
* The language page for a visitor of the root page. A language that the visitor chose comes
* first, then the browser languages. The country of the IP address decides only when the
* browser sends no language, and it picks the script of a bare `zh`.
*/
function visitorLanguage({ cookie, acceptLanguage, country }) {
	const chosen = cookie === null ? null : cookieValue(cookie, LANGUAGE_COOKIE);
	if (isLanguage(chosen)) return chosen;
	const tags = acceptedLanguages(acceptLanguage ?? "");
	if (tags.length > 0) return matchLanguage(tags, country);
	return country && COUNTRY_LANGUAGES[country] || "en";
}
//#endregion
//#region src/links.ts
var REPOSITORY = "https://github.com/ahonn/grkit";
//#endregion
//#region src/newestApk.ts
/**
* The APK on the prerelease `app-latest`, which App Build fills with each build. The link uses it
* only when the newest app release cannot be found, because a deleted `app-latest` breaks it.
*/
var FALLBACK_APK = `${REPOSITORY}/releases/download/app-latest/GRKit.apk`;
/**
* The feed of the newest releases. The worker reads it, not the GitHub API: without a token, the
* API limits each address, and every worker on a Cloudflare address shares that limit.
*/
var RELEASE_FEED = `${REPOSITORY}/releases.atom`;
/** The newest app releases that the worker tries, newest first, before it uses the fallback. */
var TRIED_VERSIONS = 3;
/** The versions of the app releases (`app-v<version>`) in a release feed, newest first. */
function appVersions(feed) {
	const versions = /* @__PURE__ */ new Set();
	for (const match of feed.matchAll(/\/releases\/tag\/app-v(\d+\.\d+\.\d+)"/g)) versions.add(match[1]);
	const parts = (version) => version.split(".").map(Number);
	return [...versions].sort((a, b) => {
		const [x, y] = [parts(a), parts(b)];
		return y[0] - x[0] || y[1] - x[1] || y[2] - x[2];
	});
}
/** The APK that App Build puts on the release of an app version. */
function versionApk(version) {
	return `${REPOSITORY}/releases/download/app-v${version}/GRKit-${version}.apk`;
}
/**
* The APK of the newest app release that has one. A release has no APK for a short time while App
* Build makes it, so each candidate is checked. Any failure gives the fallback.
*/
async function newestApk() {
	try {
		const feed = await fetch(RELEASE_FEED);
		if (!feed.ok) return FALLBACK_APK;
		for (const version of appVersions(await feed.text()).slice(0, TRIED_VERSIONS)) {
			const apk = versionApk(version);
			const check = await fetch(apk, {
				method: "HEAD",
				redirect: "manual"
			});
			if (check.status === 302 || check.ok) return apk;
		}
	} catch {}
	return FALLBACK_APK;
}
//#endregion
//#region src/edge.ts
/** How long each data center keeps the address of the newest APK, and the fallback after a failure. */
var NEWEST_APK_SECONDS = 3600;
var FALLBACK_APK_SECONDS = 300;
/** Sends the APK path to the APK of the newest app release, which a cache keeps for an hour. */
async function apkRedirect(request, context) {
	const cache = typeof caches === "undefined" ? void 0 : caches.default;
	const key = new URL("/app/newest-apk", request.url).href;
	let location = await (await cache?.match(key))?.text();
	if (!location) {
		location = await newestApk();
		const seconds = location === FALLBACK_APK ? FALLBACK_APK_SECONDS : NEWEST_APK_SECONDS;
		const stored = cache?.put(key, new Response(location, { headers: { "Cache-Control": `max-age=${seconds}` } }));
		if (stored) context?.waitUntil(stored);
	}
	return new Response(null, {
		status: 302,
		headers: {
			Location: location,
			"Cache-Control": "public, max-age=600"
		}
	});
}
var edge_default = { async fetch(request, env, context) {
	const url = new URL(request.url);
	if (url.pathname === "/app/GRKit.apk" && (request.method === "GET" || request.method === "HEAD")) return apkRedirect(request, context);
	if (url.pathname === "/" && (request.method === "GET" || request.method === "HEAD")) {
		const language = visitorLanguage({
			cookie: request.headers.get("Cookie"),
			acceptLanguage: request.headers.get("Accept-Language"),
			country: request.cf?.country ?? null
		});
		if (language !== "en") {
			url.pathname = LANGUAGE_PATHS[language];
			return new Response(null, {
				status: 302,
				headers: {
					Location: url.href,
					"Cache-Control": "private, no-store",
					Vary: "Accept-Language, Cookie"
				}
			});
		}
	}
	const asset = await env.ASSETS.fetch(request);
	const response = new Response(asset.body, asset);
	for (const [name, value] of Object.entries({
		"Content-Security-Policy": "default-src 'self'; script-src 'self' 'wasm-unsafe-eval' https://plausible.techflow.studio 'sha256-/6SBPqW+GW+//4nlXX6Y1nR9dWlh0gsQJ6KK71djH6A='; style-src 'self' 'unsafe-hashes' 'sha256-NamvEQbYOZLzIpvbEHTXsTsIEFfHGOX+IkN82LVT1A4=' 'sha256-ZnrWpQYDFI/TmwMC1PkPM0pRo2op5vmZPUnbCzBEXD0=' 'sha256-tPlu9AUDHlHy+I+j2qOHmW810JQa5vHdQap4rO0I59k=' 'sha256-2iC95E8wv/B7hf3E+gbxGBwTBo83Rwmt8s/y1Pulcnw=' 'sha256-VL7z6fdRNANnD+G6b64pPfmMjjGi2NCfDrG4zBPiy7Y=' 'sha256-lJxWhGoILzz/6e3wBSUELVQP325OD8VPBzJ8Bhfw9M0=' 'sha256-TqiaSclY5fZtAPCH8eES4vFc20E9a6VZ3SkKB3xlYk0=' 'sha256-ZPHQZ0i1zFXIZnZ4coyednH35d3rskV/n+C5TZ7wKzY=' 'sha256-vo8361nuOl48rs065DnLkKoPz37YSlP/GcusHtuGGPc=' 'sha256-yr0/IQmNLUSp+AWFXCgMHOxbnQ4Z72ThGNasJm81g3k=' 'sha256-Qs5gmTPtJViW9Bmq4RB4AU/jKCGGmFkna2A/kkC0/JE=' 'sha256-e+asQ9hujND2SutjeuMFYaiQA8/9siO6/BfQb0Qu/wo=' 'sha256-be+4cjCjYuZdbd2D+fmAqHn7Sc/wz7eDg4GbiTEH3Yk=' 'sha256-vpCwT/2DchmpARhQZRaiOxKh0gKarLiUXAqnPk9QWt0='; font-src 'self'; img-src 'self' blob: data:; connect-src 'self' https://plausible.techflow.studio; object-src 'none'; base-uri 'none'; form-action 'none'; frame-ancestors 'none'",
		"X-Content-Type-Options": "nosniff",
		"Referrer-Policy": "strict-origin-when-cross-origin",
		"Permissions-Policy": "camera=(), microphone=(), geolocation=()"
	})) if (!response.headers.has(name)) response.headers.set(name, value);
	response.headers.append("Vary", "Accept-Language, Cookie");
	return response;
} };
//#endregion
export { edge_default as default };
