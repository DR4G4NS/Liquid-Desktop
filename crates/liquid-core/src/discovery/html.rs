//! Extract navigation links from bounded HTML. No scripts, frames or subresources run.
use html5ever::tokenizer::{
    BufferQueue, StartTag, TagToken, Token, TokenSink, TokenSinkResult, Tokenizer, states::RawKind,
};

#[derive(Default)]
pub(super) struct Links {
    pub(super) base: Option<String>,
    pub(super) hrefs: Vec<(String, bool)>,
    pub(super) truncated: bool,
    pub(super) blocked: bool,
}

impl TokenSink for Links {
    type Handle = ();

    fn process_token(&mut self, token: Token, _: u64) -> TokenSinkResult<()> {
        let TagToken(tag) = token else {
            return TokenSinkResult::Continue;
        };
        if tag.kind != StartTag {
            return TokenSinkResult::Continue;
        }
        let attr = |name: &str| {
            tag.attrs
                .iter()
                .find(|a| a.name.local.as_ref() == name)
                .map(|a| a.value.as_ref())
        };
        match tag.name.as_ref() {
            "script" => return TokenSinkResult::RawData(RawKind::ScriptData),
            "style" | "iframe" | "xmp" | "noembed" | "noscript" | "noframes" => {
                return TokenSinkResult::RawData(RawKind::Rawtext);
            }
            "textarea" | "title" => return TokenSinkResult::RawData(RawKind::Rcdata),
            "plaintext" => return TokenSinkResult::Plaintext,
            "base" if self.base.is_none() => self.base = attr("href").map(str::to_owned),
            "meta"
                if attr("name").is_some_and(|v| {
                    v.eq_ignore_ascii_case("robots") || v.eq_ignore_ascii_case("liquid")
                }) =>
            {
                self.blocked |= attr("content").is_some_and(nofollow);
            }
            "a" | "area" if !attr("rel").is_some_and(nofollow) => {
                if let Some(href) = attr("href") {
                    if self.hrefs.len() >= 256 || href.len() > 8192 {
                        self.truncated = true;
                    } else {
                        self.hrefs
                            .push((href.to_owned(), attr("download").is_some()));
                    }
                }
            }
            _ => {}
        }
        TokenSinkResult::Continue
    }
}

pub(super) fn nofollow(text: &str) -> bool {
    text.split(|c: char| c.is_ascii_whitespace() || c == ',')
        .any(|word| word.eq_ignore_ascii_case("nofollow") || word.eq_ignore_ascii_case("none"))
}

pub(super) fn links(text: &str) -> Links {
    let mut tokenizer = Tokenizer::new(Links::default(), Default::default());
    let mut queue = BufferQueue::default();
    queue.push_back(text.into());
    let _ = tokenizer.feed(&mut queue);
    tokenizer.end();
    tokenizer.sink
}
