//! # Answer 17.11: Making real requests
//!
//! ## Why
//!
//! A response with an error status is still a successful HTTP exchange, so `reqwest` doesn't
//! fail by itself; `error_for_status` opts in. Reuse one `Client`, as it keeps a connection
//! pool, and always set a timeout.

use reqwest::StatusCode;
use reqwest::blocking::Client;

#[derive(Debug)]
enum FetchError {
    NotFound,
    Http(reqwest::Error),
}

impl From<reqwest::Error> for FetchError {
    fn from(e: reqwest::Error) -> Self {
        FetchError::Http(e)
    }
}

fn fetch(client: &Client, url: &str) -> Result<String, FetchError> {
    let response = client.get(url).send()?;
    if response.status() == StatusCode::NOT_FOUND {
        return Err(FetchError::NotFound);
    }
    Ok(response.error_for_status()?.text()?)
}

fn main() {
    // Scratch space: call your code from here and print things.
}

#[cfg(test)]
mod tests {
    use super::*;

    use std::io::{BufRead, BufReader, Write};
    use std::net::TcpListener;

    /// A tiny local server, so that the test needs no internet access.
    fn serve() -> String {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let address = listener.local_addr().unwrap();
        std::thread::spawn(move || {
            for stream in listener.incoming() {
                let mut stream = stream.unwrap();
                let mut lines = BufReader::new(stream.try_clone().unwrap()).lines();
                let request = lines.next().unwrap().unwrap();
                while lines.next().is_some_and(|l| !l.unwrap().is_empty()) {}
                let (status, body) = match request.split(' ').nth(1).unwrap() {
                    "/ok" => ("200 OK", "hello"),
                    "/broken" => ("500 Internal Server Error", "oops"),
                    _ => ("404 Not Found", "nothing here"),
                };
                let len = body.len();
                write!(
                    stream,
                    "HTTP/1.1 {status}\r\nContent-Length: {len}\r\nConnection: close\r\n\r\n{body}"
                )
                .unwrap();
            }
        });
        format!("http://{address}")
    }
    #[test]
    fn fetches() {
        let base = serve();
        let client = Client::builder()
            .no_proxy()
            .timeout(std::time::Duration::from_secs(5))
            .build()
            .unwrap();
        assert_eq!(fetch(&client, &format!("{base}/ok")).unwrap(), "hello");
        assert!(matches!(
            fetch(&client, &format!("{base}/nope")),
            Err(FetchError::NotFound)
        ));
        let Err(FetchError::Http(e)) = fetch(&client, &format!("{base}/broken")) else {
            panic!("expected an error")
        };
        assert_eq!(e.status(), Some(StatusCode::INTERNAL_SERVER_ERROR));
    }
}
