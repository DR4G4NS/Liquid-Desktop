//! Public 1fichier links. No account, token API, CAPTCHA handling or JS
//! execution. Only the documented file URL and a single guest form are used.
//! https://1fichier.com/hlp.html#liensacces
use super::{hosting::is_html, validate_url};
use html5ever::tokenizer::{
    BufferQueue, CharacterTokens, EndTag, TagToken, Token, TokenSink, TokenSinkResult, Tokenizer,
    states::RawKind,
};
use liquid_protocol::{Problem, storage::MAX_HTTP_URL_BYTES};
use reqwest::header::{CONTENT_DISPOSITION, CONTENT_TYPE, HeaderMap};
use std::time::Duration;
use url::Url;

enum Step {
    Landing,
    Waiting(Duration),
    Submitted,
    File,
}

pub(super) struct OneFichier {
    endpoint: Url,
    step: Step,
}

fn interaction() -> Problem {
    Problem::new(
        "onefichier_interaction",
        "1fichier necesita una acción en el navegador",
        "Completa la espera o la verificación y pega el enlace de descarga",
    )
}

fn invalid() -> Problem {
    Problem::new(
        "shared_link_invalid",
        "El enlace de descarga no es válido",
        "Copia el enlace completo del archivo",
    )
}

fn secure(url: &Url) -> bool {
    url.scheme() == "https"
        && url.port().is_none()
        && url.fragment().is_none()
        && validate_url(url).is_ok()
}

fn file_id(s: &str) -> bool {
    (6..=64).contains(&s.len()) && s.bytes().all(|b| b.is_ascii_alphanumeric())
}

fn storage_host(host: &str) -> bool {
    host.strip_suffix(".1fichier.com")
        .and_then(|name| name.split_once('-'))
        .is_some_and(|(zone, node)| {
            zone.len() == 1
                && zone.as_bytes()[0].is_ascii_lowercase()
                && (1..=3).contains(&node.len())
                && node.bytes().all(|b| b.is_ascii_digit())
        })
}

fn storage_url(url: &Url) -> bool {
    storage_host(url.host_str().unwrap_or_default())
        && secure(url)
        && url.path().strip_prefix('/').is_some_and(file_id)
        && matches!(url.query(), None | Some("inline" | "inline=1"))
}

impl OneFichier {
    pub(super) fn parse(url: &Url) -> Result<Option<(Self, Url)>, Problem> {
        let host = url.host_str().unwrap_or_default();
        let (endpoint, step) = if storage_host(host) {
            if !storage_url(url) {
                return Err(invalid());
            }
            (url.clone(), Step::File)
        } else {
            let id = match host {
                "1fichier.com" | "www.1fichier.com" => {
                    if url.path().starts_with("/dir/") {
                        return Err(Problem::new(
                            "shared_link_folder",
                            "El enlace abre una carpeta",
                            "Copia el enlace de cada archivo que quieras descargar",
                        ));
                    }
                    if url.path() != "/" || url.query().is_none() {
                        return Ok(None);
                    }
                    let mut args = url.query().unwrap_or_default().split('&');
                    let id = args.next().unwrap_or_default();
                    // Only recognized display options may be omitted. Never
                    // forward a password or an arbitrary action to a POST.
                    if !file_id(id)
                        || !args.all(|arg| matches!(arg, "inline" | "inline=1" | "lg=en" | "lg=fr"))
                    {
                        return Err(invalid());
                    }
                    id
                }
                // Legacy links documented at /hlp.html#verificationdeliens.
                _ => match host.strip_suffix(".1fichier.com") {
                    Some(id)
                        if matches!(id.len(), 10 | 20)
                            && file_id(id)
                            && url.path() == "/"
                            && url.query().is_none() =>
                    {
                        id
                    }
                    _ => return Ok(None),
                },
            };
            validate_url(url)?;
            if url.port().is_some() || url.fragment().is_some() {
                return Err(invalid());
            }
            let endpoint =
                Url::parse(&format!("https://1fichier.com/?{id}")).map_err(|_| invalid())?;
            (endpoint, Step::Landing)
        };
        Ok(Some((
            Self {
                endpoint: endpoint.clone(),
                step,
            },
            endpoint,
        )))
    }

    pub(super) fn allows(&self, url: &Url) -> bool {
        // The service can redirect a public CDN share straight to storage.
        // Once a specific download button was followed, pin its entire URL.
        url == &self.endpoint
            || (matches!(self.step, Step::Landing | Step::Submitted) && storage_url(url))
    }

    pub(super) fn take_post_delay(&mut self) -> Option<Duration> {
        let Step::Waiting(delay) = self.step else {
            return None;
        };
        self.step = Step::Submitted;
        Some(delay)
    }

    /// The only form the engine can submit. Neither the HTML nor a redirect
    /// can supply fields, cookies, a different origin, or a different file.
    pub(super) fn guest_request(
        &self,
        client: &reqwest::Client,
        current: &Url,
    ) -> Result<reqwest::RequestBuilder, Problem> {
        if !matches!(self.step, Step::Submitted)
            || current != &self.endpoint
            || current.host_str() != Some("1fichier.com")
            || current.path() != "/"
            || !secure(current)
            || !current.query().is_some_and(file_id)
        {
            return Err(interaction());
        }
        Ok(client
            .post(current.clone())
            .header(reqwest::header::ORIGIN, "https://1fichier.com")
            .header(CONTENT_TYPE, "application/x-www-form-urlencoded")
            .body(""))
    }

    pub(super) fn follow_html(&mut self, page: &Url, bytes: &[u8]) -> Result<Url, Problem> {
        if !matches!(self.step, Step::Landing | Step::Submitted) || page != &self.endpoint {
            return Err(interaction());
        }
        let doc = guest_page(bytes)?;
        if doc.text.limited && doc.action.as_deref() == Some(page.as_str()) {
            return Err(Problem::new(
                "rate_limited",
                "1fichier requiere una espera entre descargas",
                "Espera el plazo indicado por 1fichier antes de reanudar",
            ));
        }
        if doc.invalid_timer {
            return Err(interaction());
        }
        match (doc.action, doc.delay, doc.ticket) {
            (Some(action), Some(delay), None)
                if matches!(self.step, Step::Landing) && doc.button && action == page.as_str() =>
            {
                self.step = Step::Waiting(delay);
            }
            (None, None, Some(target)) if storage_url(&target) => {
                self.step = Step::File;
                self.endpoint = target;
            }
            _ => return Err(interaction()),
        }
        Ok(self.endpoint.clone())
    }

    pub(super) fn accepts_file(&self, url: &Url, headers: &HeaderMap) -> bool {
        if !self.allows(url) || is_html(headers) || matches!(self.step, Step::Waiting(_)) {
            return false;
        }
        let mut types = headers.get_all(CONTENT_TYPE).iter();
        let Some(content_type) = types.next().and_then(|t| t.to_str().ok()) else {
            return false;
        };
        let mime = content_type
            .split(';')
            .next()
            .unwrap_or_default()
            .trim()
            .to_ascii_lowercase();
        if types.next().is_some()
            || content_type.contains(',')
            || !mime.contains('/')
            || matches!(
                mime.as_str(),
                "application/json" | "application/xml" | "text/xml"
            )
            || mime.ends_with("+json")
        {
            return false;
        }
        let mut dispositions = headers.get_all(CONTENT_DISPOSITION).iter();
        dispositions.next().is_some_and(|value| {
            let kind = value
                .as_bytes()
                .split(|b| *b == b';')
                .next()
                .unwrap_or_default()
                .trim_ascii();
            kind.eq_ignore_ascii_case(b"attachment")
                || (storage_url(url) && kind.eq_ignore_ascii_case(b"inline"))
        }) && dispositions.next().is_none()
    }
}

fn guest_page(bytes: &[u8]) -> Result<GuestPage, Problem> {
    if bytes.len() > 128 * 1024 {
        return Err(interaction());
    }
    let html = std::str::from_utf8(bytes).map_err(|_| interaction())?;
    let mut tokenizer = Tokenizer::new(GuestPage::default(), Default::default());
    let mut queue = BufferQueue::default();
    queue.push_back(html.into());
    let _ = tokenizer.feed(&mut queue);
    tokenizer.end();
    let doc = tokenizer.sink;
    if doc.blocked || doc.in_form || doc.script.is_some() {
        return Err(interaction());
    }
    Ok(doc)
}

/// Read only the public label. The account's wait status must never cause
/// a preview to submit the form, consume a ticket or start a transfer.
pub(super) fn preview_name(bytes: &[u8]) -> Result<String, Problem> {
    let doc = guest_page(bytes)?;
    if doc.text.invalid
        || !doc.text.parents.is_empty()
        || doc.ticket.is_some()
        || !doc
            .action
            .as_deref()
            .and_then(|s| s.strip_prefix("https://1fichier.com/?"))
            .is_some_and(file_id)
    {
        return Err(interaction());
    }
    doc.text
        .name
        .filter(|name| liquid_protocol::browser_capture::valid_filename(name))
        .ok_or_else(interaction)
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Context {
    Other,
    Hidden,
    Tier,
    Name,
    Alert,
}

/// Track the visible nesting of the provider's labels, separately from
/// download eligibility. No HTML, URL or arbitrary notice leaves the parser.
#[derive(Default)]
struct PageText {
    parents: Vec<(html5ever::LocalName, Context)>,
    name: Option<String>,
    invalid: bool,
    limited: bool,
    alert: String,
}

impl PageText {
    fn context(&self) -> Context {
        self.parents.last().map_or(Context::Other, |entry| entry.1)
    }

    fn start(&mut self, name: &html5ever::LocalName, hidden: bool, role: Context) {
        let parent = self.context();
        self.invalid |= parent == Context::Name || self.parents.len() >= 64;
        if self.invalid {
            return;
        }
        let invisible = hidden || parent == Context::Hidden;
        if role == Context::Name {
            self.invalid = invisible || parent != Context::Tier || self.name.is_some();
            self.name = Some(String::new());
        }
        if !matches!(
            name.as_ref(),
            "area"
                | "base"
                | "br"
                | "col"
                | "embed"
                | "hr"
                | "img"
                | "input"
                | "link"
                | "meta"
                | "param"
                | "source"
                | "track"
                | "wbr"
        ) {
            self.parents
                .push((name.clone(), if invisible { Context::Hidden } else { role }));
        }
    }

    fn text(&mut self, text: &str) {
        match self.context() {
            Context::Name => {
                if let Some(name) = &mut self.name {
                    if name.len() + text.len() <= 240 {
                        name.push_str(text);
                    } else {
                        self.invalid = true;
                    }
                }
            }
            Context::Alert => self.alert.push_str(text),
            _ => {}
        }
    }

    fn end(&mut self, name: &html5ever::LocalName) {
        let Some((start, role)) = self.parents.pop() else {
            self.invalid = true;
            return;
        };
        self.invalid |= &start != name;
        if role == Context::Alert {
            self.limited |= self
                .alert
                .contains("Without subscription, you must wait between downloads.");
            self.alert.clear();
        }
    }
}

#[derive(Default)]
struct GuestPage {
    text: PageText,
    action: Option<String>,
    in_form: bool,
    button: bool,
    script: Option<String>,
    delay: Option<Duration>,
    invalid_timer: bool,
    ticket: Option<Url>,
    blocked: bool,
}

impl GuestPage {
    fn read_countdown(&mut self, script: &str) {
        if challenge(script) {
            self.blocked = true;
            return;
        }
        let Some((_, rest)) = script.split_once("var ct = ") else {
            return;
        };
        // Read only the declared countdown of the observed one-second
        // timer. Never shorten a longer wait, guess a missing one or loop.
        let seconds = rest
            .split_once(';')
            .and_then(|(n, _)| n.parse::<u64>().ok());
        if self.delay.is_some()
            || rest.contains("var ct = ")
            || !rest.contains("setTimeout('ctt()', 1000)")
            || !rest.contains("$('#dlw').removeAttr(\"disabled\")")
            || !rest.contains("$('#f1').submit()")
            || !matches!(seconds, Some(1..=120))
        {
            self.invalid_timer = true;
        } else {
            self.delay = seconds.map(Duration::from_secs);
        }
    }
}

fn challenge(value: &str) -> bool {
    let value = value.to_ascii_lowercase();
    ["captcha", "turnstile", "challenge", "cf-chl-"]
        .iter()
        .any(|marker| value.contains(marker))
}

impl TokenSink for GuestPage {
    type Handle = ();

    fn process_token(&mut self, token: Token, _: u64) -> TokenSinkResult<()> {
        use TokenSinkResult::{Continue, RawData};
        let tag = match token {
            CharacterTokens(text) => {
                if let Some(script) = &mut self.script {
                    script.push_str(&text);
                } else {
                    self.text.text(&text);
                }
                return Continue;
            }
            TagToken(tag) => tag,
            _ => return Continue,
        };
        if tag.kind == EndTag {
            self.text.end(&tag.name);
            match tag.name.as_ref() {
                "form" => self.in_form = false,
                "script" => {
                    if let Some(script) = self.script.take() {
                        self.read_countdown(&script);
                    }
                }
                _ => {}
            }
            return Continue;
        }
        let attr = |name: &str| {
            tag.attrs
                .iter()
                .find(|a| a.name.local.as_ref() == name)
                .map(|a| a.value.as_ref())
        };
        let class = |value: &str| {
            attr("class")
                .unwrap_or_default()
                .split_ascii_whitespace()
                .any(|s| s == value)
        };
        let hidden = || {
            attr("hidden").is_some()
                || class("hidden")
                || attr("inert").is_some()
                || attr("aria-hidden") == Some("true")
                || attr("style").is_some_and(|style| {
                    let style = style
                        .split_ascii_whitespace()
                        .collect::<String>()
                        .to_ascii_lowercase();
                    style.contains("display:none") || style.contains("visibility:hidden")
                })
        };
        let role = match tag.name.as_ref() {
            "div" if self.in_form && class("tier-body") => Context::Tier,
            "span" if class("tier-name") => Context::Name,
            "div" if self.in_form && class("notice") && class("notice-alert") => Context::Alert,
            _ => Context::Other,
        };
        self.text.start(&tag.name, hidden(), role);
        self.blocked |= attr("data-sitekey").is_some()
            || attr("id") == Some("modal-msg")
            || ["src", "class", "id"]
                .iter()
                .filter_map(|k| attr(k))
                .any(challenge);
        match tag.name.as_ref() {
            "script" => {
                self.script = Some(String::new());
                return RawData(RawKind::ScriptData);
            }
            "style" | "noscript" | "xmp" | "noembed" | "noframes" => {
                return RawData(RawKind::Rawtext);
            }
            "title" => return RawData(RawKind::Rcdata),
            "template" | "plaintext" | "iframe" | "base" | "textarea" => self.blocked = true,
            "form" => {
                self.blocked |= self.action.is_some()
                    || hidden()
                    || attr("id") != Some("f1")
                    || attr("method") != Some("post")
                    || attr("onsubmit").is_some()
                    || attr("action").is_none_or(|s| s.len() > MAX_HTTP_URL_BYTES);
                self.in_form = true;
                self.action = attr("action").map(str::to_owned);
            }
            "select" if self.in_form => self.blocked = true,
            "input" => {
                self.blocked |= !self.in_form
                    || attr("type") != Some("checkbox")
                    || !matches!(attr("name"), Some("dl_no_ssl" | "dlinline"))
                    || attr("checked").is_some()
                    || attr("required").is_some();
            }
            "button" if self.in_form => {
                self.blocked |= self.button
                    || hidden()
                    || attr("id") != Some("dlw")
                    || !class("btn-general")
                    || !class("btn-orange")
                    || attr("disabled").is_none()
                    || ["name", "formaction", "onclick"]
                        .iter()
                        .any(|k| attr(k).is_some());
                self.button = true;
            }
            "a" if class("ok") && class("btn-general") && class("btn-orange") => {
                let target = attr("href")
                    .filter(|s| s.len() <= MAX_HTTP_URL_BYTES)
                    .and_then(|s| Url::parse(s).ok());
                self.blocked |= self.ticket.is_some()
                    || target.is_none()
                    || hidden()
                    || attr("aria-disabled") == Some("true")
                    || ["onclick", "disabled"].iter().any(|k| attr(k).is_some());
                self.ticket = target;
            }
            _ => {}
        }
        Continue
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const LANDING: &str = "https://1fichier.com/?abcdefghijklmnopqrst";
    const STORAGE: &str = "https://o-7.1fichier.com/d0000000000";
    // Structural markers observed on the public guest pages. Labels are
    // deliberately omitted as they depend on the server-selected locale.
    const FORM: &str = r#"
        <script>
          var ct = 60;
          function ctt() {
             if (ct > 0) { setTimeout('ctt()', 1000); }
             else { $('#dlw').removeAttr("disabled").click(function(){ $('#f1').submit(); }); }
          }
        </script>
        <form id="f1" method="post" action="https://1fichier.com/?abcdefghijklmnopqrst">
          <input type="checkbox" name="dl_no_ssl"/>
          <input type="checkbox" name="dlinline"/>
          <button id="dlw" class="btn-general btn-orange" disabled></button>
        </form>"#;
    const BUTTON: &str = r#"<a class="ok btn-general btn-orange"
                              href="https://o-7.1fichier.com/d0000000000"></a>"#;

    fn url(value: &str) -> Url {
        Url::parse(value).unwrap()
    }

    fn start() -> (OneFichier, Url) {
        OneFichier::parse(&url(LANDING)).unwrap().unwrap()
    }

    fn named_form(name: &str) -> String {
        FORM.replace("</form>", &format!(
            r#"<div class="tier"><div class="tier-body"><span class="tier-name">{name}</span></div></div></form>"#
        ))
    }

    #[test]
    fn preview_reads_one_visible_name_from_the_guest_form() {
        let html = named_form("Vía Láctea &amp; M31.fit");
        assert_eq!(
            preview_name(html.as_bytes()).unwrap(),
            "Vía Láctea & M31.fit"
        );
        let label = r#"<span class="tier-name">other.fit</span>"#;
        for invalid in [
            label.to_owned(),
            format!("<script>{label}</script>"),
            FORM.replace("</form>", &format!("{label}</form>")),
            html.replace("tier-body", "unrelated"),
            html.replace(LANDING, STORAGE),
            html.replace("<span ", "<span hidden "),
            html.replace("<span ", "<span style=\"visibility:hidden\" "),
            html.replace("<div ", "<div aria-hidden=\"true\" "),
            html.replace("</span>", &format!("</span>{label}")),
            named_form("<b>other.fit</b>"),
            named_form("&#46;&#46;/escape"),
            named_form("NUL.txt"),
            named_form("a&#8238;b.fit"),
            named_form(&"x".repeat(241)),
            format!("{html}{}", " ".repeat(128 * 1024)),
        ] {
            assert!(preview_name(invalid.as_bytes()).is_err(), "{invalid:.96}");
        }
    }

    #[test]
    fn quota_notice_stops_the_guest_flow_but_does_not_hide_a_public_name() {
        let message = "Without subscription, you must wait between downloads.";
        let notice = format!(
            r#"<div class="notice notice-alert"><b>Warning!</b><br>{message}<br>You must wait 54 minutes</div>"#
        );
        let html = named_form("result.fit")
            .replace("60;", "54*60;")
            .replace("</form>", &format!("{notice}</form>"));
        let (mut link, page) = start();
        assert_eq!(preview_name(html.as_bytes()).unwrap(), "result.fit");
        assert_eq!(
            link.follow_html(&page, html.as_bytes()).unwrap_err().code,
            "rate_limited"
        );
        assert_eq!(link.take_post_delay(), None);
        for not_quota in [
            html.replace("notice-alert", "other"),
            html.replace(message, "Complete the challenge"),
            html.replace(&notice, &format!("<script>{notice}</script>")),
            html.replace(&notice, &format!("<div hidden>{notice}</div>")),
            format!(r#"{html}<div class="h-captcha"></div>"#),
        ] {
            assert_eq!(
                link.follow_html(&page, not_quota.as_bytes())
                    .unwrap_err()
                    .code,
                "onefichier_interaction"
            );
            assert_eq!(link.take_post_delay(), None);
        }
    }

    #[test]
    fn guest_countdown_precedes_exactly_one_post_then_a_pinned_get() {
        let (mut link, page) = start();
        assert_eq!(link.take_post_delay(), None);
        assert_eq!(link.follow_html(&page, FORM.as_bytes()).unwrap(), page);
        assert!(link.follow_html(&page, BUTTON.as_bytes()).is_err());
        assert_eq!(link.take_post_delay(), Some(Duration::from_secs(60)));
        assert_eq!(link.take_post_delay(), None);
        assert!(link.follow_html(&page, FORM.as_bytes()).is_err());
        assert_eq!(link.take_post_delay(), None);
        let file = link.follow_html(&page, BUTTON.as_bytes()).unwrap();
        assert_eq!(file, url(STORAGE));
        assert!(!link.allows(&page));
        assert!(!link.allows(&url("https://o-7.1fichier.com/d1111111111")));
        assert!(link.follow_html(&file, FORM.as_bytes()).is_err());
        assert_eq!(link.take_post_delay(), None);
    }

    #[test]
    fn guest_post_is_empty_and_bound_to_the_confirmed_page() {
        let (mut link, page) = start();
        let client = reqwest::Client::new();
        assert!(link.guest_request(&client, &page).is_err());
        link.follow_html(&page, FORM.as_bytes()).unwrap();
        assert!(link.guest_request(&client, &page).is_err());
        assert_eq!(link.take_post_delay(), Some(Duration::from_secs(60)));
        for other in [
            STORAGE,
            "https://1fichier.com/?different",
            "https://example.org/",
        ] {
            assert!(link.guest_request(&client, &url(other)).is_err());
        }
        let request = link.guest_request(&client, &page).unwrap().build().unwrap();
        assert_eq!(request.method(), reqwest::Method::POST);
        assert_eq!(request.url(), &page);
        assert_eq!(
            request.headers()[reqwest::header::ORIGIN],
            "https://1fichier.com"
        );
        assert_eq!(
            request.headers()[CONTENT_TYPE],
            "application/x-www-form-urlencoded"
        );
        assert_eq!(request.body().unwrap().as_bytes(), Some(&b""[..]));
        for key in ["cookie", "authorization", "referer", "range"] {
            assert!(!request.headers().contains_key(key));
        }
        link.follow_html(&page, BUTTON.as_bytes()).unwrap();
        assert!(link.guest_request(&client, &page).is_err());
    }

    #[test]
    fn challenges_other_actions_and_long_waits_are_never_submitted() {
        for html in [
            FORM.replace("60;", "121;"),
            FORM.replace("60;", "0;"),
            FORM.replace("1000", "1500"),
            FORM.replace("var ct", "var ct = 1; var ct"),
            FORM.replace("method=\"post\"", "method=\"get\""),
            FORM.replace(LANDING, STORAGE),
            FORM.replace("abcdefghijklmnopqrst", "otherfile123"),
            FORM.replace("checkbox", "password"),
            FORM.replace("checkbox", "hidden"),
            FORM.replace("name=\"dl_no_ssl\"", "name=\"dl_no_ssl\" checked"),
            format!(r#"{FORM}<div class="h-captcha"></div>"#),
            format!(r#"{FORM}<script src="https://captcha.invalid/"></script>"#),
            format!(r#"{FORM}<script>window.turnstile.render()</script>"#),
            FORM.replace("<button", "<button hidden"),
            BUTTON.replace("<a ", "<a style=\"display: none\" "),
            format!(r#"{FORM}<div id="modal-msg"></div>"#),
            format!("{FORM}{FORM}"),
            format!("{FORM}{BUTTON}"),
            format!("{BUTTON}{BUTTON}"),
            format!("<script>{BUTTON}</script>"),
            format!("<template>{BUTTON}</template>"),
            BUTTON.replace("o-7.1fichier.com", "o-7.1fichier.com.invalid"),
            BUTTON.replace("https:", "http:"),
            "x".repeat(128 * 1024 + 1),
        ] {
            let (mut link, page) = start();
            let problem = link.follow_html(&page, html.as_bytes()).unwrap_err();
            assert_eq!(problem.code, "onefichier_interaction");
            assert!(!problem.message.contains("abcdefghijklmnopqrst"));
            assert!(!problem.action.contains("d0000000000"));
            assert_eq!(link.take_post_delay(), None);
        }
    }

    #[test]
    fn direct_links_and_cdn_hops_reject_login_pages_and_ambiguous_headers() {
        let (link, page) = start();
        let file = url(STORAGE);
        let mut headers = HeaderMap::new();
        headers.insert(CONTENT_TYPE, "application/octet-stream".parse().unwrap());
        assert!(!link.accepts_file(&page, &headers));
        headers.insert(CONTENT_DISPOSITION, "attachment".parse().unwrap());
        assert!(link.accepts_file(&file, &headers));
        let (direct, target) = OneFichier::parse(&file).unwrap().unwrap();
        assert!(direct.accepts_file(&target, &headers));
        assert!(!direct.allows(&page));
        for value in [
            "https://1fichier.com/?anothertoken",
            "https://other.1fichier.com/d0000000000",
            "https://o-7.1fichier.com/d0000000000?pass=secret",
            "https://o-7.1fichier.com:8443/d0000000000",
            "https://user@o-7.1fichier.com/d0000000000",
            "https://o-7.1fichier.com/d0000000000/extra",
            "http://o-7.1fichier.com/d0000000000",
        ] {
            assert!(!link.allows(&url(value)));
        }
        headers.append(CONTENT_DISPOSITION, "inline".parse().unwrap());
        assert!(!link.accepts_file(&file, &headers));
        headers.insert(CONTENT_DISPOSITION, "attachment".parse().unwrap());
        for kind in [
            "text/html; charset=utf-8",
            "application/json",
            "application/xhtml+xml",
        ] {
            headers.insert(CONTENT_TYPE, kind.parse().unwrap());
            assert!(!link.accepts_file(&file, &headers));
        }
    }

    #[test]
    fn canonicalizes_only_recognized_public_file_links() {
        for source in [
            "http://www.1fichier.com/?abcdefghijklmnopqrst&inline",
            "https://abcdefghijklmnopqrst.1fichier.com/",
        ] {
            let (_, first) = OneFichier::parse(&url(source)).unwrap().unwrap();
            assert_eq!(first.as_str(), LANDING);
        }
        for source in [
            "https://1fichier.com/?abcdefghijklmnopqrst&password=private",
            "https://1fichier.com/dir/folder",
            "https://1fichier.com/?bad%20id",
            "https://1fichier.com:8000/?abcdefghijklmnopqrst",
            "https://1fichier.com/?abcdefghijklmnopqrst#secret",
        ] {
            assert!(OneFichier::parse(&url(source)).is_err());
        }
        for other in [
            "https://1fichier.com/hlp.html",
            "https://1fichier.com.example/?abcdef",
        ] {
            assert!(OneFichier::parse(&url(other)).unwrap().is_none());
        }
    }
}
