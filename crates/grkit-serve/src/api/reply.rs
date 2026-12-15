use crate::protocol::{Problem, ProblemCode};
use serde_json::Value;

pub struct Reply {
    pub status: u16,
    pub body: Vec<u8>,
    headers: Vec<(String, String)>,
}
impl Reply {
    pub fn json(status: u16, body: Value) -> Self {
        Self {
            status,
            body: serde_json::to_vec(&body).expect("JSON value"),
            headers: vec![
                (
                    "Content-Type".into(),
                    if status >= 400 {
                        "application/problem+json"
                    } else {
                        "application/json"
                    }
                    .into(),
                ),
                ("Cache-Control".into(), "no-store".into()),
            ],
        }
    }
    /// A reply without a body, such as 204.
    pub fn empty(status: u16) -> Self {
        Self {
            status,
            body: Vec::new(),
            headers: vec![("Cache-Control".into(), "no-store".into())],
        }
    }
    pub fn binary(status: u16, body: Vec<u8>, content_type: &str) -> Self {
        Self {
            status,
            body,
            headers: vec![("Cache-Control".into(), "no-cache".into())],
        }
        .header("Content-Type", content_type.to_owned())
    }
    /// The value of a response header.
    #[cfg(test)]
    pub(crate) fn header_value(&self, name: &str) -> Option<&str> {
        self.headers
            .iter()
            .find(|(key, _)| key.eq_ignore_ascii_case(name))
            .map(|(_, value)| value.as_str())
    }
    /// The JSON body of the reply.
    #[cfg(test)]
    pub(crate) fn value(&self) -> Value {
        serde_json::from_slice(&self.body).expect("a JSON body")
    }
    /// The code of a problem reply, or an empty text.
    #[cfg(test)]
    pub(crate) fn code(&self) -> String {
        self.value()["code"].as_str().unwrap_or("").to_owned()
    }
    pub fn header(mut self, name: &str, value: String) -> Self {
        if name.is_empty()
            || !name.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-')
            || value.bytes().any(|b| b < 32 || b == 127)
        {
            return Self::problem(Problem::new(
                500,
                ProblemCode::InvalidResponseHeader,
                "The server could not construct a response header.",
            ));
        }
        self.headers
            .retain(|(key, _)| !key.eq_ignore_ascii_case(name));
        self.headers.push((name.to_owned(), value));
        self
    }
    /// A problem with the code of its status (`crate::error_code`).
    pub fn error(status: u16, detail: &str) -> Self {
        Self::problem(Problem::new(status, crate::error_code(status), detail))
    }
    pub fn problem(problem: Problem) -> Self {
        Self::json(
            problem.status,
            serde_json::to_value(crate::protocol::Document::of(&problem)).expect("problem JSON"),
        )
    }
    pub fn to_bytes(&self) -> Vec<u8> {
        let mut head = format!(
            "HTTP/1.1 {} {}\r\nContent-Length: {}\r\nConnection: close\r\n",
            self.status,
            crate::reason(self.status),
            self.body.len()
        );
        for (name, value) in &self.headers {
            head.push_str(&format!("{name}: {value}\r\n"));
        }
        head.push_str("\r\n");
        let mut bytes = head.into_bytes();
        bytes.extend_from_slice(&self.body);
        bytes
    }
}

pub(super) fn not_found() -> Reply {
    Reply::problem(Problem::new(
        404,
        ProblemCode::NotFound,
        "The resource does not exist.",
    ))
}

pub(super) fn unavailable(code: ProblemCode, detail: &str) -> Reply {
    Reply::problem(Problem::new(503, code, detail))
}
