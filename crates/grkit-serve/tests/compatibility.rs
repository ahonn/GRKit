use grkit_serve::{parse, route::Route, transport::admit};
use serde_json::Value;

#[test]
fn historical_phone_requests_still_pass_transport_and_route_checks() {
    let samples: Value =
        serde_json::from_str(include_str!("../../../tests/compatibility/v1.json")).unwrap();
    let local = "192.168.0.1:8080".parse().unwrap();
    for sample in samples["requests"].as_array().unwrap() {
        let method = sample[0].as_str().unwrap();
        let path = sample[1].as_str().unwrap();
        let headers=sample.get(2).map(|value|format!(
            "Content-Type: application/json\r\nContent-Length: {}\r\nX-GRKit-Boot-Id: boot-test\r\n",value.to_string().len()
        )).unwrap_or_default();
        let head = format!("{method} {path} HTTP/1.1\r\nHost: {local}\r\n{headers}\r\n");
        let req = parse(head.as_bytes()).unwrap();
        let route = Route::parse(&req.path).unwrap_or_else(|| panic!("{path}"));
        assert!(route.methods().contains(&method), "{method} {path}");
        assert!(admit(&req, local).is_ok(), "{method} {path}");
    }
}
