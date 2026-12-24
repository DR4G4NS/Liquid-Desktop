//! User-requested HTML discovery. Only the seed's exact origin can receive HTTP requests.
mod html;
mod robots;

use liquid_protocol::{
    Problem,
    batch::MAX_BATCH_TEXT_BYTES,
    discovery::{DiscoveryReply, DiscoveryRequest},
};
use reqwest::{Client, Method, Response, StatusCode, header};
use std::{
    collections::{HashSet, VecDeque},
    sync::Mutex,
    time::Duration,
};
use tokio::{
    sync::Semaphore,
    time::{Instant, sleep_until, timeout_at},
};
use url::Url;

const PAGE_BYTES: usize = 256 * 1024;
const TOTAL_BYTES: usize = 2 * 1024 * 1024;
const MAX_PAGES: u16 = 32;
const MAX_LINKS: usize = 64;
const MAX_REQUESTS: usize = 64;
const RATE: Duration = Duration::from_millis(250);
const DEADLINE: Duration = Duration::from_secs(7);
static SCAN: Semaphore = Semaphore::const_new(1);
// SCAN serializes attempts, including those made by consecutive scans.
static LAST_REQUEST: Mutex<Option<(Instant, Duration)>> = Mutex::new(None);

struct DiscoveryAttempt(Duration);

impl Drop for DiscoveryAttempt {
    fn drop(&mut self) {
        // Receiving headers establishes that the origin saw the request. Starting
        // the wait here also covers delayed connections, errors and cancellation.
        *LAST_REQUEST.lock().unwrap_or_else(|e| e.into_inner()) = Some((Instant::now(), self.0));
    }
}

fn problem(code: &'static str) -> Problem {
    let (message, action) = match code {
        "discovery_busy" => (
            "Hay otro rastreo en curso",
            "Espera a que termine y reintenta",
        ),
        "discovery_input" => (
            "URL o profundidad no admitida",
            "Usa una URL HTTP(S) absoluta sin credenciales y una profundidad de 0 a 3",
        ),
        "discovery_filter" => (
            "Filtro de ruta no válido",
            "Usa hasta 256 bytes de texto sin caracteres de control",
        ),
        "discovery_robots" => (
            "El origen no permite el rastreo o no se pudo comprobar robots.txt",
            "Selecciona los enlaces manualmente desde el navegador",
        ),
        "discovery_timeout" => (
            "Se alcanzó el plazo del rastreo",
            "Prueba con una página más específica o usa el navegador",
        ),
        "discovery_type" => (
            "La página no es HTML UTF-8",
            "Usa una página HTML estática o selecciona enlaces desde el navegador",
        ),
        "discovery_rate" => (
            "El origen pidió reducir la frecuencia",
            "Espera antes de iniciar otro rastreo",
        ),
        "discovery_limit" => (
            "El rastreo alcanzó su límite de recursos",
            "Prueba con una página más específica",
        ),
        _ => (
            "No se pudo leer la página solicitada",
            "Comprueba la dirección y la conexión y vuelve a intentarlo",
        ),
    };
    Problem::new(code, message, action)
}

fn within_origin(url: &Url, seed: &Url) -> bool {
    matches!(url.scheme(), "http" | "https")
        && url.origin() == seed.origin()
        && url.username().is_empty()
        && url.password().is_none()
        && url.as_str().len() <= 8192
}

fn html_response(response: &Response) -> bool {
    response
        .headers()
        .get(header::CONTENT_TYPE)
        .and_then(|v| v.to_str().ok())
        .and_then(|v| v.split(';').next())
        .is_some_and(|v| v.trim().eq_ignore_ascii_case("text/html"))
}

struct Scan {
    client: Client,
    deadline: Instant,
    remaining: usize,
    requests: usize,
    delay: Duration,
    reply: DiscoveryReply,
}

impl Scan {
    fn partial(&mut self, reason: &str) {
        self.reply.truncated = true;
        self.reply.reason.get_or_insert_with(|| reason.to_owned());
    }

    async fn request(&mut self, method: Method, url: &Url) -> Result<Response, Problem> {
        if self.requests >= MAX_REQUESTS {
            return Err(problem("discovery_limit"));
        }
        let last = *LAST_REQUEST.lock().unwrap_or_else(|e| e.into_inner());
        if let Some((last, previous_delay)) = last {
            sleep_until(last + self.delay.max(previous_delay)).await;
        }
        let _attempt = DiscoveryAttempt(self.delay);
        self.requests += 1;
        let response = self
            .client
            .request(method, url.clone())
            .header(header::ACCEPT_ENCODING, "identity")
            .send()
            .await
            .map_err(|_| problem("discovery_fetch"))?;
        if matches!(
            response.status(),
            StatusCode::TOO_MANY_REQUESTS | StatusCode::SERVICE_UNAVAILABLE
        ) {
            return Err(problem("discovery_rate"));
        }
        Ok(response)
    }

    async fn body(&mut self, mut response: Response, cap: usize) -> Result<String, Problem> {
        let limit = self.remaining.min(cap);
        if response.content_length().is_some_and(|n| n > limit as u64) {
            return Err(problem("discovery_limit"));
        }
        let mut data = Vec::new();
        while let Some(chunk) = response
            .chunk()
            .await
            .map_err(|_| problem("discovery_fetch"))?
        {
            if chunk.len() > limit - data.len() {
                return Err(problem("discovery_limit"));
            }
            self.remaining -= chunk.len();
            data.extend_from_slice(&chunk);
        }
        String::from_utf8(data).map_err(|_| problem("discovery_type"))
    }

    async fn robots(&mut self, seed: &Url) -> Result<robots::Policy, Problem> {
        let url = seed
            .join("/robots.txt")
            .map_err(|_| problem("discovery_input"))?;
        let response = self.request(Method::GET, &url).await?;
        match response.status() {
            StatusCode::NOT_FOUND | StatusCode::GONE => Ok(robots::Policy::default()),
            status if status.is_success() => robots::parse(&self.body(response, 64 * 1024).await?),
            _ => Err(problem("discovery_robots")),
        }
    }

    async fn page(&mut self, url: &Url, child: bool) -> Result<Option<html::Links>, Problem> {
        if child {
            let head = self.request(Method::HEAD, url).await?;
            if !head.status().is_success() || !html_response(&head) {
                return Ok(None);
            }
        }
        let response = self.request(Method::GET, url).await?;
        if !response.status().is_success() {
            return Err(problem("discovery_fetch"));
        }
        if !html_response(&response) {
            return Err(problem("discovery_type"));
        }
        if response
            .headers()
            .get_all("x-robots-tag")
            .iter()
            .any(|h| h.to_str().is_ok_and(html::nofollow))
        {
            return Ok(None);
        }
        Ok(Some(html::links(&self.body(response, PAGE_BYTES).await?)))
    }

    async fn crawl(&mut self, seed: Url, max_depth: u8) -> Result<(), Problem> {
        let policy = self.robots(&seed).await?;
        if policy.delay > self.delay {
            self.delay = policy.delay;
            // A denied seed may end the scan immediately after robots.txt.
            // Carry its delay to the next scan without resetting the timestamp.
            if let Some((_, delay)) = LAST_REQUEST
                .lock()
                .unwrap_or_else(|e| e.into_inner())
                .as_mut()
            {
                *delay = policy.delay;
            }
        }
        if !policy.allows(&seed) {
            return Err(problem("discovery_robots"));
        }
        let mut queue = VecDeque::from([(seed.clone(), 0)]);
        let mut seen = HashSet::from([seed.clone()]);
        let mut text_bytes = 0;
        while let Some((page, depth)) = queue.pop_front() {
            if self.reply.pages >= MAX_PAGES {
                self.partial("discovery_limit");
                break;
            }
            let link_set = match self.page(&page, depth > 0).await {
                Ok(Some(links)) => links,
                Ok(None) => {
                    self.reply.skipped = self.reply.skipped.saturating_add(1);
                    continue;
                }
                Err(e)
                    if depth > 0
                        && matches!(e.code.as_str(), "discovery_fetch" | "discovery_type") =>
                {
                    self.reply.skipped = self.reply.skipped.saturating_add(1);
                    self.partial(&e.code);
                    continue;
                }
                Err(e) => return Err(e),
            };
            self.reply.pages += 1;
            if link_set.blocked {
                continue;
            }
            if link_set.truncated {
                self.partial("discovery_limit");
            }
            let base = link_set
                .base
                .as_deref()
                .and_then(|href| page.join(href).ok())
                .unwrap_or(page);
            for (href, download) in link_set.hrefs {
                let Ok(mut url) = base.join(&href) else {
                    continue;
                };
                url.set_fragment(None);
                if !within_origin(&url, &seed) || !policy.allows(&url) {
                    self.reply.skipped = self.reply.skipped.saturating_add(1);
                    continue;
                }
                if seen.contains(&url) {
                    continue;
                }
                let size = url.as_str().len() + 1;
                if self.reply.urls.len() == MAX_LINKS || size + text_bytes > MAX_BATCH_TEXT_BYTES {
                    self.partial("discovery_limit");
                    return Ok(());
                }
                text_bytes += size;
                self.reply.urls.push(url.to_string());
                seen.insert(url.clone());
                if depth < max_depth && !download {
                    queue.push_back((url, depth + 1));
                }
            }
        }
        Ok(())
    }
}

pub async fn call(request: DiscoveryRequest) -> Result<DiscoveryReply, Problem> {
    let DiscoveryRequest::Crawl {
        url,
        depth,
        path_contains,
    } = request;
    if path_contains.len() > 256 || path_contains.chars().any(char::is_control) {
        return Err(problem("discovery_filter"));
    }
    if depth > 3 || url.len() > 8192 || url.chars().any(char::is_control) {
        return Err(problem("discovery_input"));
    }
    let mut seed = Url::parse(&url).map_err(|_| problem("discovery_input"))?;
    if !matches!(seed.scheme(), "http" | "https")
        || seed.host().is_none()
        || !within_origin(&seed, &seed)
    {
        return Err(problem("discovery_input"));
    }
    seed.set_fragment(None);
    let _permit = SCAN.try_acquire().map_err(|_| problem("discovery_busy"))?;
    let client = Client::builder()
        .redirect(reqwest::redirect::Policy::none())
        .retry(reqwest::retry::never())
        .referer(false)
        .no_proxy()
        .user_agent("Liquid/0.1")
        .connect_timeout(Duration::from_secs(2))
        .timeout(Duration::from_secs(4))
        .build()
        .map_err(|_| problem("discovery_fetch"))?;
    let mut scan = Scan {
        client,
        deadline: Instant::now() + DEADLINE,
        remaining: TOTAL_BYTES,
        requests: 0,
        delay: RATE,
        reply: DiscoveryReply {
            urls: Vec::new(),
            pages: 0,
            skipped: 0,
            truncated: false,
            reason: None,
        },
    };
    let result = timeout_at(scan.deadline, scan.crawl(seed, depth))
        .await
        .unwrap_or_else(|_| Err(problem("discovery_timeout")));
    if let Err(error) = result {
        if scan.reply.pages == 0 {
            return Err(error);
        }
        scan.partial(&error.code);
    }
    // Filter the bounded preview, so navigation can still reach a matching file
    // through an index page whose own name differs. Never match private queries.
    if !path_contains.is_empty() {
        scan.reply
            .urls
            .retain(|raw| Url::parse(raw).is_ok_and(|url| url.path().contains(&path_contains)));
    }
    Ok(scan.reply)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::{Arc, Mutex};
    use tokio::io::{AsyncBufReadExt, AsyncWriteExt, BufReader};
    use tokio::net::TcpListener;

    #[test]
    fn robots_merges_exact_groups_and_normalizes_unreserved_octets() {
        let rules=robots::parse("User-agent: *\nDisallow: /\nUser-agent: LIQUID\nDisallow: /%70rivate\nAllow: /private/open$\nUser-agent: Liquid\nDisallow: /*.bin$\nAllow: /good.bin$\nDisallow: /test?q=secret\nDisallow: /foo%2fbar\n").unwrap();
        let url = |s: &str| Url::parse(&format!("https://test.invalid{s}")).unwrap();
        for s in [
            "/private",
            "/%70rivate/sub",
            "/private/open/sub",
            "/x.bin",
            "/test?q=secret",
            "/foo%2Fbar",
        ] {
            assert!(!rules.allows(&url(s)), "{s}");
        }
        for s in [
            "/",
            "/good.bin",
            "/private/open",
            "/foo/bar",
            "/pub?download=1",
        ] {
            assert!(rules.allows(&url(s)), "{s}");
        }
        let seed = url("/");
        assert!(!within_origin(
            &Url::parse("blob:https://test.invalid/id").unwrap(),
            &seed
        ));
        assert!(!within_origin(
            &Url::parse("https://user:test@test.invalid/file").unwrap(),
            &seed
        ));
        let rules = robots::parse("User-agent: *\nDisallow: /deny\nAllow: /deny\n").unwrap();
        assert!(rules.allows(&url("/deny")));
    }

    #[tokio::test]
    async fn real_scan_is_read_only_same_origin_rate_limited_and_returns_a_reviewable_subset() {
        let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let base = format!("http://{}", listener.local_addr().unwrap());
        let events = Arc::new(Mutex::new(Vec::new()));
        let record = events.clone();
        let task = tokio::spawn(async move {
            let mut first_request = true;
            while let Ok((stream, _)) = listener.accept().await {
                let mut io = BufReader::new(stream);
                if first_request {
                    // Delay delivery of the first request to the origin application.
                    tokio::time::sleep(Duration::from_millis(180)).await;
                }
                let mut line = String::new();
                if io.read_line(&mut line).await.unwrap() == 0 {
                    continue;
                }
                let mut fields = line.split_whitespace();
                let method = fields.next().unwrap().to_owned();
                let path = fields.next().unwrap().to_owned();
                record
                    .lock()
                    .unwrap()
                    .push((method.clone(), path.clone(), Instant::now()));
                loop {
                    line.clear();
                    if io.read_line(&mut line).await.unwrap() == 0 || line == "\r\n" {
                        break;
                    }
                }
                let (kind, body) = match path.as_str() {
                    "/robots.txt" if first_request => {
                        first_request = false;
                        ("text/plain", "User-agent: Liquid\nDisallow: /secret\n")
                    }
                    "/robots.txt" => (
                        "text/plain",
                        "User-agent: Liquid\nDisallow: /secret\nCrawl-delay: 0.32\n",
                    ),
                    "/" => (
                        "text/html",
                        "<base href='/dir/'><a href='p'>next</a><a href='p#fragment'>duplicate</a><a href='/file' download>Get</a><a href='/secret'>Forbidden</a><a href='http://example.invalid/outside'>Outside</a><script>var s='<a href=/script>'</script><a rel=nofollow href='/nofollow'>ignore</a>",
                    ),
                    "/dir/p" => ("text/html", "<a download href='leaf?a=1&amp;b=2'>leaf</a>"),
                    "/limit" => ("text/html", ""),
                    _ => ("application/octet-stream", "abc"),
                };
                let many = (path == "/limit").then(|| {
                    (0..76)
                        .map(|i| format!("<a href='/f{i}'>f</a>"))
                        .collect::<String>()
                });
                let body = many.as_deref().unwrap_or(body);
                let reply = format!(
                    "HTTP/1.1 200 OK\r\nContent-Type: {kind}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",
                    body.len(),
                    if method == "HEAD" { "" } else { body }
                );
                let _ = io.get_mut().write_all(reply.as_bytes()).await;
            }
        });
        let reply = call(DiscoveryRequest::Crawl {
            url: format!("{base}/"),
            depth: 1,
            path_contains: String::new(),
        })
        .await
        .unwrap();
        assert_eq!(reply.pages, 2);
        assert!(!reply.truncated);
        assert_eq!(
            reply.urls,
            [
                format!("{base}/dir/p"),
                format!("{base}/file"),
                format!("{base}/dir/leaf?a=1&b=2")
            ]
        );
        {
            let calls = events.lock().unwrap();
            assert_eq!(
                calls
                    .iter()
                    .map(|(m, p, _)| (m.as_str(), p.as_str()))
                    .collect::<Vec<_>>(),
                [
                    ("GET", "/robots.txt"),
                    ("GET", "/"),
                    ("HEAD", "/dir/p"),
                    ("GET", "/dir/p")
                ]
            );
            assert!(
                calls
                    .windows(2)
                    .all(|p| p[1].2 - p[0].2 >= Duration::from_millis(250)),
                "Origin timestamps: {calls:?}"
            );
        }
        for (filter, expected) in [
            ("leaf", vec![format!("{base}/dir/leaf?a=1&b=2")]),
            ("a=1", vec![]),
        ] {
            let filtered = call(DiscoveryRequest::Crawl {
                url: format!("{base}/"),
                depth: 1,
                path_contains: filter.to_owned(),
            })
            .await
            .unwrap();
            assert_eq!(filtered.urls, expected);
        }
        let limited = call(DiscoveryRequest::Crawl {
            url: format!("{base}/limit"),
            depth: 0,
            path_contains: String::new(),
        })
        .await
        .unwrap();
        assert_eq!(limited.urls.len(), MAX_LINKS);
        assert!(limited.truncated);
        assert_eq!(limited.reason.as_deref(), Some("discovery_limit"));
        for _ in 0..2 {
            let error = call(DiscoveryRequest::Crawl {
                url: format!("{base}/secret"),
                depth: 0,
                path_contains: String::new(),
            })
            .await
            .unwrap_err();
            assert_eq!(error.code, "discovery_robots");
        }
        let calls = events.lock().unwrap();
        let last = &calls[calls.len() - 2..];
        assert!(
            last.iter()
                .all(|(m, p, _)| m == "GET" && p == "/robots.txt")
        );
        assert!(
            last[1].2 - last[0].2 >= Duration::from_millis(320),
            "{last:?}"
        );
        task.abort();
    }
}
