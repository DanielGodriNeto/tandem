//! RSS 2.0, RSS 1.0 (RDF) and Atom parser for the feed reader.
//!
//! A feed is untrusted input from the network, so this is a small tokenizer written for the job,
//! not a general XML library:
//! - A DOCTYPE is skipped whole (its internal subset too). No entity is ever defined, loaded or
//!   expanded beyond the five built-in ones and numeric references, so there is no XXE and no
//!   "billion laughs". An unknown `&name;` stays as the literal text.
//! - Hard limits: input size, element depth, number of items and the length of every text.
//! - Item text is turned into plain text (tags dropped, `script`/`style` content dropped). The UI
//!   draws it with `textContent`; nothing here produces HTML.
//! - A link survives only when it resolves to an http(s) address without a user name.

use url::Url;

/// Largest feed read, in bytes. The fetcher uses the same cap.
pub const MAX_INPUT: usize = 2 * 1024 * 1024;
/// Items kept from one feed (the newest in document order).
pub const MAX_ITEMS: usize = 60;
const MAX_DEPTH: usize = 48;
const MAX_FEED_TITLE: usize = 120;
const MAX_ITEM_TITLE: usize = 300;
const MAX_SUMMARY: usize = 400;
const MAX_URL: usize = 2_048;
const MAX_KEY_SOURCE: usize = 2_048;
/// Raw characters kept of one field before it is reduced to plain text.
const MAX_RAW_FIELD: usize = 64 * 1024;

#[derive(Debug, PartialEq, Eq)]
pub enum ParseError {
    TooBig,
    /// Not text XML (empty, binary, UTF-16).
    NotXml,
    /// XML, but not RSS, RDF or Atom.
    NotAFeed,
    Malformed,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Item {
    /// Stable id of the item inside its feed (hash of the guid, link or title).
    pub key: String,
    pub title: String,
    /// http(s) address, or empty when the item had none usable.
    pub url: String,
    /// Unix seconds, 0 when the feed gave no readable date.
    pub time: i64,
    /// Plain text, at most `MAX_SUMMARY` characters.
    pub summary: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Feed {
    pub title: String,
    pub items: Vec<Item>,
}

/// Parses `bytes`; relative links resolve against `base` (the feed address).
pub fn parse(bytes: &[u8], base: &str) -> Result<Feed, ParseError> {
    if bytes.len() > MAX_INPUT {
        return Err(ParseError::TooBig);
    }
    let text = decode(bytes)?;
    let base = Url::parse(base).ok();
    Reader::new(&text, base.as_ref()).run()
}

/// Text of the document. UTF-8 (the default) or a declared Latin-1 / Windows-1252; UTF-16 is refused.
fn decode(bytes: &[u8]) -> Result<String, ParseError> {
    let bytes = bytes.strip_prefix(&[0xEF, 0xBB, 0xBF][..]).unwrap_or(bytes);
    if bytes.is_empty() || bytes.starts_with(&[0xFE, 0xFF]) || bytes.starts_with(&[0xFF, 0xFE]) || bytes.contains(&0) {
        return Err(ParseError::NotXml);
    }
    let head = String::from_utf8_lossy(&bytes[..bytes.len().min(200)]).to_ascii_lowercase();
    let latin = head.starts_with("<?xml") && (head.contains("iso-8859-1") || head.contains("windows-1252"));
    if latin {
        return Ok(bytes.iter().map(|b| char::from(*b)).collect());
    }
    Ok(String::from_utf8_lossy(bytes).into_owned())
}

/// One lexical unit of the document.
enum Token<'a> {
    Start { name: String, attrs: Vec<(String, String)>, empty: bool },
    End(String),
    Text(String),
    /// Character data, never decoded.
    Cdata(&'a str),
}

/// Walks the text and hands out tokens. Comments, processing instructions and the DOCTYPE vanish.
struct Lexer<'a> {
    src: &'a str,
    at: usize,
}

impl<'a> Lexer<'a> {
    fn next(&mut self) -> Result<Option<Token<'a>>, ParseError> {
        loop {
            let rest = &self.src[self.at..];
            if rest.is_empty() {
                return Ok(None);
            }
            if !rest.starts_with('<') {
                let end = rest.find('<').unwrap_or(rest.len());
                self.at += end;
                return Ok(Some(Token::Text(decode_entities(&rest[..end]))));
            }
            if let Some(after) = rest.strip_prefix("<!--") {
                self.at += 4 + after.find("-->").ok_or(ParseError::Malformed)? + 3;
            } else if let Some(after) = rest.strip_prefix("<![CDATA[") {
                let end = after.find("]]>").ok_or(ParseError::Malformed)?;
                self.at += 9 + end + 3;
                return Ok(Some(Token::Cdata(&after[..end])));
            } else if rest.starts_with("<?") {
                self.at += rest.find("?>").ok_or(ParseError::Malformed)? + 2;
            } else if rest.starts_with("<!") {
                self.at += declaration_len(rest)?;
            } else if let Some(after) = rest.strip_prefix("</") {
                let end = after.find('>').ok_or(ParseError::Malformed)?;
                self.at += 2 + end + 1;
                return Ok(Some(Token::End(after[..end].trim().to_ascii_lowercase())));
            } else {
                let (token, used) = start_tag(rest)?;
                self.at += used;
                return Ok(Some(token));
            }
        }
    }
}

/// Length of a `<!...>` declaration (a DOCTYPE). Brackets and quotes are tracked so an internal
/// subset with `>` inside it is skipped as a whole. Nothing in it is ever interpreted.
fn declaration_len(rest: &str) -> Result<usize, ParseError> {
    let (mut depth, mut quote) = (0usize, None::<char>);
    for (i, c) in rest.char_indices() {
        match (quote, c) {
            (Some(q), c) if c == q => quote = None,
            (Some(_), _) => {}
            (None, '"' | '\'') => quote = Some(c),
            (None, '[') => depth += 1,
            (None, ']') => depth = depth.saturating_sub(1),
            (None, '>') if depth == 0 => return Ok(i + 1),
            _ => {}
        }
    }
    Err(ParseError::Malformed)
}

fn is_name_end(c: char) -> bool {
    c.is_whitespace() || matches!(c, '/' | '>' | '=')
}

/// Parses `<name attr="v" ...>` at the start of `rest`; returns the token and the bytes used.
fn start_tag(rest: &str) -> Result<(Token<'static>, usize), ParseError> {
    let mut at = 1;
    let name_len = rest[at..].find(is_name_end).ok_or(ParseError::Malformed)?;
    if name_len == 0 {
        return Err(ParseError::Malformed);
    }
    let name = rest[at..at + name_len].to_ascii_lowercase();
    at += name_len;
    let mut attrs = Vec::new();
    loop {
        at += rest[at..].len() - rest[at..].trim_start().len();
        let tail = &rest[at..];
        if tail.starts_with("/>") {
            return Ok((Token::Start { name, attrs, empty: true }, at + 2));
        }
        if tail.starts_with('>') {
            return Ok((Token::Start { name, attrs, empty: false }, at + 1));
        }
        if tail.is_empty() {
            return Err(ParseError::Malformed);
        }
        let key_len = tail.find(is_name_end).unwrap_or(tail.len());
        if key_len == 0 {
            // A stray `/` or `=`: step over it so the loop always moves forward.
            at += tail.chars().next().map_or(1, char::len_utf8);
            continue;
        }
        let key = tail[..key_len].to_ascii_lowercase();
        at += key_len;
        at += rest[at..].len() - rest[at..].trim_start().len();
        if !rest[at..].starts_with('=') {
            continue;
        }
        at += 1;
        at += rest[at..].len() - rest[at..].trim_start().len();
        let value = &rest[at..];
        let (raw, used) = match value.chars().next() {
            Some(q @ ('"' | '\'')) => {
                let end = value[1..].find(q).ok_or(ParseError::Malformed)?;
                (&value[1..1 + end], end + 2)
            }
            Some(_) => {
                let end = value.find(|c: char| c.is_whitespace() || c == '>').unwrap_or(value.len());
                (&value[..end], end)
            }
            None => return Err(ParseError::Malformed),
        };
        at += used;
        if attrs.len() < 16 {
            attrs.push((key, decode_entities(raw)));
        }
    }
}

/// The five built-in entities and numeric references. Anything else stays as written.
pub fn decode_entities(text: &str) -> String {
    if !text.contains('&') {
        return text.to_string();
    }
    let mut out = String::with_capacity(text.len());
    let mut rest = text;
    while let Some(amp) = rest.find('&') {
        out.push_str(&rest[..amp]);
        rest = &rest[amp..];
        match semicolon_within(rest, 12).and_then(|end| entity(&rest[1..end]).map(|c| (c, end))) {
            Some((decoded, end)) => {
                out.push(decoded);
                rest = &rest[end + 1..];
            }
            None => {
                out.push('&');
                rest = &rest[1..];
            }
        }
    }
    out.push_str(rest);
    out
}

/// Index of the first ; among the first window bytes of 	ext. A bounded search, so a text full of & stays linear.
fn semicolon_within(text: &str, window: usize) -> Option<usize> {
    text.as_bytes().iter().take(window).position(|b| *b == b';')
}

fn entity(name: &str) -> Option<char> {
    match name {
        "amp" => Some('&'),
        "lt" => Some('<'),
        "gt" => Some('>'),
        "quot" => Some('"'),
        "apos" => Some('\''),
        "nbsp" => Some(' '),
        _ => {
            let digits = name.strip_prefix('#')?;
            let code = match digits.strip_prefix(['x', 'X']) {
                Some(hex) => u32::from_str_radix(hex, 16).ok()?,
                None => digits.parse::<u32>().ok()?,
            };
            char::from_u32(code).filter(|c| !c.is_control() || matches!(c, '\n' | '\t'))
        }
    }
}

/// Which field of an item the text being read belongs to.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Field {
    Title,
    Link,
    Id,
    Time(u8),
    Summary,
    Content,
}

/// Lower number wins: the publication date beats the update date.
fn time_rank(name: &str) -> Option<u8> {
    match name {
        "pubdate" | "published" | "dc:date" | "issued" => Some(0),
        "updated" | "modified" | "a10:updated" => Some(1),
        _ => None,
    }
}

fn field_of(name: &str) -> Option<Field> {
    match name {
        "title" => Some(Field::Title),
        "link" => Some(Field::Link),
        "guid" | "id" => Some(Field::Id),
        "description" | "summary" => Some(Field::Summary),
        "content:encoded" | "content" => Some(Field::Content),
        other => time_rank(other).map(Field::Time),
    }
}

#[derive(Default)]
struct Draft {
    title: String,
    link: String,
    /// Atom `<link href>`: an `alternate` (or untyped) link, else any other.
    atom_alternate: Option<String>,
    atom_other: Option<String>,
    id: String,
    time: Option<(u8, i64)>,
    summary: String,
    content: String,
}

struct Reader<'a> {
    lexer: Lexer<'a>,
    base: Option<&'a Url>,
    stack: Vec<String>,
    atom: bool,
    /// A feed root element (rss, rdf or feed) was seen.
    rooted: bool,
    feed_title: String,
    items: Vec<Item>,
    draft: Option<Draft>,
    item_depth: usize,
    field: Option<(Field, usize)>,
    buf: String,
}

impl<'a> Reader<'a> {
    fn new(src: &'a str, base: Option<&'a Url>) -> Self {
        Self { lexer: Lexer { src, at: 0 }, base, stack: Vec::new(), atom: false, rooted: false, feed_title: String::new(), items: Vec::new(), draft: None, item_depth: 0, field: None, buf: String::new() }
    }

    fn run(mut self) -> Result<Feed, ParseError> {
        while let Some(token) = self.lexer.next()? {
            match token {
                Token::Start { name, attrs, empty } => self.start(name, &attrs, empty)?,
                Token::End(name) => self.end(&name),
                Token::Text(text) => self.text(&text),
                Token::Cdata(text) => self.text(text),
            }
            if self.items.len() >= MAX_ITEMS {
                break;
            }
        }
        if !self.rooted {
            return Err(ParseError::NotAFeed);
        }
        Ok(Feed { title: self.feed_title, items: self.items })
    }

    fn start(&mut self, name: String, attrs: &[(String, String)], empty: bool) -> Result<(), ParseError> {
        if self.stack.is_empty() {
            self.atom = match name.as_str() {
                "feed" => true,
                "rss" | "rdf:rdf" | "rdf" => false,
                _ => return Err(ParseError::NotAFeed),
            };
            self.rooted = true;
        }
        let depth = self.stack.len();
        if depth >= MAX_DEPTH {
            return Err(ParseError::Malformed);
        }
        if self.draft.is_none() && (name == "item" || name == "entry") {
            self.draft = Some(Draft::default());
            self.item_depth = depth;
        } else if self.draft.is_some() && depth == self.item_depth + 1 {
            self.begin_field(&name, attrs, depth);
        } else if self.draft.is_none() && name == "title" && self.feed_title.is_empty() && self.is_channel_level(depth) {
            self.field = Some((Field::Title, depth));
            self.buf.clear();
        }
        if empty {
            self.finish(&name, depth);
        } else {
            self.stack.push(name);
        }
        Ok(())
    }

    /// The channel title sits at depth 1 in Atom and at depth 2 (inside `channel`) in RSS and RDF.
    fn is_channel_level(&self, depth: usize) -> bool {
        if self.atom { depth == 1 } else { depth == 2 && self.stack.get(1).is_some_and(|c| c == "channel") }
    }

    fn begin_field(&mut self, name: &str, attrs: &[(String, String)], depth: usize) {
        let Some(field) = field_of(name) else { return };
        if field == Field::Link {
            self.note_atom_link(attrs);
        }
        self.field = Some((field, depth));
        self.buf.clear();
    }

    /// `<link href="..." rel="...">` of Atom. RSS 2.0 puts the address in the element text instead.
    fn note_atom_link(&mut self, attrs: &[(String, String)]) {
        let Some(draft) = self.draft.as_mut() else { return };
        let get = |k: &str| attrs.iter().find(|(name, _)| name == k).map(|(_, v)| v.as_str());
        let Some(href) = get("href").filter(|h| !h.is_empty() && h.len() <= MAX_URL) else { return };
        match get("rel").unwrap_or("alternate") {
            "alternate" => draft.atom_alternate.get_or_insert_with(|| href.to_string()),
            "self" | "edit" | "enclosure" | "replies" | "related" => return,
            _ => draft.atom_other.get_or_insert_with(|| href.to_string()),
        };
    }

    fn text(&mut self, text: &str) {
        if self.field.is_none() || self.buf.len() >= MAX_RAW_FIELD {
            return;
        }
        let room = MAX_RAW_FIELD - self.buf.len();
        let mut cut = text.len().min(room);
        while !text.is_char_boundary(cut) {
            cut -= 1;
        }
        self.buf.push_str(&text[..cut]);
    }

    fn end(&mut self, name: &str) {
        let Some(pos) = self.stack.iter().rposition(|open| open == name) else { return };
        self.stack.truncate(pos + 1);
        let depth = pos;
        self.finish(name, depth);
        self.stack.pop();
    }

    /// An element at `depth` closed (or was empty): store its text, or finish the item.
    fn finish(&mut self, name: &str, depth: usize) {
        if let Some((field, _)) = self.field.filter(|(_, d)| *d == depth) {
            self.store(field);
            self.field = None;
        }
        if self.draft.is_some() && depth == self.item_depth && (name == "item" || name == "entry") {
            if let Some(draft) = self.draft.take() {
                if let Some(item) = self.build(draft) {
                    self.items.push(item);
                }
            }
        }
    }

    fn store(&mut self, field: Field) {
        let text = std::mem::take(&mut self.buf);
        let Some(draft) = self.draft.as_mut() else {
            if field == Field::Title {
                self.feed_title = plain(&text, MAX_FEED_TITLE);
            }
            return;
        };
        match field {
            Field::Title => draft.title = plain(&text, MAX_ITEM_TITLE),
            Field::Link if !self.atom => draft.link = text.trim().to_string(),
            Field::Link => {}
            Field::Id => draft.id = text.trim().chars().take(MAX_KEY_SOURCE).collect(),
            Field::Time(rank) => {
                let when = parse_time(&text);
                if when > 0 && draft.time.is_none_or(|(have, _)| rank < have) {
                    draft.time = Some((rank, when));
                }
            }
            Field::Summary => draft.summary = plain(&text, MAX_SUMMARY),
            Field::Content => draft.content = plain(&text, MAX_SUMMARY),
        }
    }

    fn build(&self, draft: Draft) -> Option<Item> {
        let link = if self.atom { draft.atom_alternate.or(draft.atom_other).unwrap_or_default() } else { draft.link };
        let url = self.resolve(&link).unwrap_or_default();
        if draft.title.is_empty() && url.is_empty() {
            return None;
        }
        let source = [draft.id.as_str(), url.as_str(), draft.title.as_str()].into_iter().find(|s| !s.is_empty()).unwrap_or_default();
        let key = format!("{:016x}", fnv1a(source.as_bytes()));
        let summary = if draft.summary.is_empty() { draft.content } else { draft.summary };
        let title = if draft.title.is_empty() { url.clone() } else { draft.title };
        Some(Item { key, title, url, time: draft.time.map_or(0, |(_, t)| t), summary })
    }

    fn resolve(&self, link: &str) -> Option<String> {
        let link = link.trim();
        if link.is_empty() || link.len() > MAX_URL {
            return None;
        }
        let url = match self.base {
            Some(base) => base.join(link).ok()?,
            None => Url::parse(link).ok()?,
        };
        let safe = matches!(url.scheme(), "http" | "https") && url.username().is_empty() && url.password().is_none() && url.host_str().is_some();
        (safe && url.as_str().len() <= MAX_URL).then(|| url.to_string())
    }
}

/// 64-bit FNV-1a: a stable, dependency-free id (not a security hash).
fn fnv1a(bytes: &[u8]) -> u64 {
    bytes.iter().fold(0xcbf2_9ce4_8422_2325, |hash, b| (hash ^ u64::from(*b)).wrapping_mul(0x0100_0000_01b3))
}

/// Text of a feed field as one plain line, at most `max` characters.
fn plain(raw: &str, max: usize) -> String {
    let text = decode_entities(&strip_markup(raw));
    let flat: String = text.chars().filter(|c| !is_invisible(*c)).map(|c| if c.is_control() { ' ' } else { c }).collect();
    let flat = flat.split_whitespace().collect::<Vec<_>>().join(" ");
    if flat.chars().count() <= max {
        return flat;
    }
    let cut: String = flat.chars().take(max.saturating_sub(1)).collect();
    format!("{}…", cut.trim_end())
}

/// Zero-width and bidirectional control characters: they hide or reorder text.
fn is_invisible(c: char) -> bool {
    matches!(c, '\u{200B}'..='\u{200F}' | '\u{202A}'..='\u{202E}' | '\u{2060}'..='\u{2064}' | '\u{2066}'..='\u{2069}' | '\u{FEFF}')
}

const BLOCK_TAGS: &[&str] = &["p", "br", "div", "li", "ul", "ol", "tr", "td", "h1", "h2", "h3", "h4", "h5", "h6", "blockquote", "pre", "hr", "table"];

/// Removes tags from HTML-looking text. `script` and `style` bodies go too; block tags become a space.
fn strip_markup(raw: &str) -> String {
    if !raw.contains('<') {
        return raw.to_string();
    }
    let lower = raw.to_ascii_lowercase();
    let mut out = String::with_capacity(raw.len());
    let mut rest = raw;
    while let Some(lt) = rest.find('<') {
        out.push_str(&rest[..lt]);
        rest = &rest[lt..];
        let looks_like_tag = rest[1..].chars().next().is_some_and(|c| c.is_ascii_alphabetic() || c == '/' || c == '!');
        if !looks_like_tag {
            out.push('<');
            rest = &rest[1..];
            continue;
        }
        let Some(gt) = rest.find('>') else { break };
        let tag = &rest[1..gt];
        let name: String = tag.trim_start_matches('/').chars().take_while(|c| c.is_ascii_alphanumeric()).collect::<String>().to_ascii_lowercase();
        rest = &rest[gt + 1..];
        if (name == "script" || name == "style") && !tag.starts_with('/') {
            let close = format!("</{name}");
            // ASCII lowercasing keeps byte positions, so lower is searched at the same offset as est.
            let from = raw.len() - rest.len();
            rest = match lower[from..].find(&close).and_then(|at| rest[at..].find('>').map(|end| at + end + 1)) {
                Some(after) => &rest[after..],
                None => "",
            };
        }
        if BLOCK_TAGS.contains(&name.as_str()) {
            out.push(' ');
        }
    }
    out.push_str(rest);
    out
}

/// Unix seconds of an ISO 8601 or RFC 822 date; 0 when it cannot be read or is out of range.
pub fn parse_time(text: &str) -> i64 {
    let text = text.trim();
    let seconds = iso_time(text).or_else(|| rfc822_time(text)).unwrap_or(0);
    if (0..=253_402_300_799).contains(&seconds) { seconds } else { 0 }
}

fn civil_days(year: i64, month: i64, day: i64) -> i64 {
    let y = if month <= 2 { year - 1 } else { year };
    let era = y.div_euclid(400);
    let yoe = y - era * 400;
    let doy = (153 * (month + if month > 2 { -3 } else { 9 }) + 2) / 5 + day - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    era * 146_097 + doe - 719_468
}

fn valid_date(year: i64, month: i64, day: i64, hour: i64, minute: i64, second: i64) -> bool {
    (1970..=9999).contains(&year) && (1..=12).contains(&month) && (1..=31).contains(&day) && hour < 24 && minute < 60 && second < 61
}

fn assemble(year: i64, month: i64, day: i64, hour: i64, minute: i64, second: i64, offset_minutes: i64) -> Option<i64> {
    valid_date(year, month, day, hour, minute, second).then(|| civil_days(year, month, day) * 86_400 + hour * 3_600 + minute * 60 + second - offset_minutes * 60)
}

fn number(text: &str) -> Option<i64> {
    (!text.is_empty() && text.len() <= 4 && text.bytes().all(|b| b.is_ascii_digit())).then(|| text.parse().ok()).flatten()
}

/// `2024-03-01T10:20:30Z`, with optional seconds, fraction and offset; or a plain date.
fn iso_time(text: &str) -> Option<i64> {
    let (date, time) = match text.split_once(['T', 't', ' ']) {
        Some((d, t)) => (d, Some(t)),
        None => (text, None),
    };
    let mut d = date.split('-');
    let (year, month, day) = (number(d.next()?)?, number(d.next()?)?, number(d.next()?)?);
    if d.next().is_some() {
        return None;
    }
    let Some(time) = time else { return assemble(year, month, day, 0, 0, 0, 0) };
    let zone_at = time.find(['Z', 'z', '+', '-']).unwrap_or(time.len());
    let (clock, zone) = time.split_at(zone_at);
    let mut c = clock.split(':');
    let (hour, minute) = (number(c.next()?)?, number(c.next()?)?);
    let second = match c.next() {
        Some(s) => number(s.split('.').next()?)?,
        None => 0,
    };
    assemble(year, month, day, hour, minute, second, zone_offset(zone)?)
}

/// `Z`, `+02:00`, `-0300`, `+02`, or empty (UTC), in minutes.
fn zone_offset(zone: &str) -> Option<i64> {
    let zone = zone.trim();
    if zone.is_empty() || zone.eq_ignore_ascii_case("z") {
        return Some(0);
    }
    let sign = match zone.chars().next()? {
        '+' => 1,
        '-' => -1,
        _ => return None,
    };
    let digits: String = zone[1..].chars().filter(|c| *c != ':').collect();
    if !digits.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    let (h, m) = match digits.len() {
        2 => (digits.parse::<i64>().ok()?, 0),
        4 => (digits[..2].parse::<i64>().ok()?, digits[2..].parse::<i64>().ok()?),
        _ => return None,
    };
    (h < 24 && m < 60).then_some(sign * (h * 60 + m))
}

const MONTHS: [&str; 12] = ["jan", "feb", "mar", "apr", "may", "jun", "jul", "aug", "sep", "oct", "nov", "dec"];

/// `Wed, 02 Oct 2002 13:00:00 GMT` and the common variants.
fn rfc822_time(text: &str) -> Option<i64> {
    let text = text.split_once(',').map_or(text, |(_, rest)| rest);
    let mut parts = text.split_whitespace();
    let day = number(parts.next()?)?;
    let month = parts.next()?.get(..3)?.to_ascii_lowercase();
    let month = MONTHS.iter().position(|m| *m == month)? as i64 + 1;
    let mut year = number(parts.next()?)?;
    if year < 100 {
        year += if year < 50 { 2000 } else { 1900 };
    }
    let clock = parts.next().unwrap_or("00:00");
    let mut c = clock.split(':');
    let (hour, minute) = (number(c.next()?)?, number(c.next()?)?);
    let second = c.next().map_or(Some(0), number)?;
    let offset = match parts.next() {
        None => 0,
        Some(zone) => named_zone(zone).or_else(|| zone_offset(zone))?,
    };
    assemble(year, month, day, hour, minute, second, offset)
}

fn named_zone(zone: &str) -> Option<i64> {
    let hours = match zone.to_ascii_uppercase().as_str() {
        "GMT" | "UT" | "UTC" | "Z" => 0,
        "EDT" => -4,
        "EST" | "CDT" => -5,
        "CST" | "MDT" => -6,
        "MST" | "PDT" => -7,
        "PST" => -8,
        _ => return None,
    };
    Some(hours * 60)
}

#[cfg(test)]
mod tests {
    use super::*;

    const BASE: &str = "https://example.com/feed.xml";

    fn rss(items: &str) -> String {
        format!(r#"<?xml version="1.0" encoding="UTF-8"?><rss version="2.0"><channel><title>Meu blog</title>{items}</channel></rss>"#)
    }

    #[test]
    fn rss_items_come_out_as_plain_text_with_resolved_links_and_dates() {
        let xml = rss(
            r#"<item><title>Olá &amp; mundo</title><link>/post/1</link><guid>g1</guid>
            <pubDate>Wed, 02 Oct 2002 13:00:00 GMT</pubDate>
            <description><![CDATA[<p>Texto <b>forte</b></p><script>alert(1)</script>fim]]></description></item>"#,
        );
        let feed = parse(xml.as_bytes(), BASE).unwrap();
        assert_eq!(feed.title, "Meu blog");
        let item = &feed.items[0];
        assert_eq!(item.title, "Olá & mundo");
        assert_eq!(item.url, "https://example.com/post/1");
        assert_eq!(item.time, 1_033_563_600);
        assert_eq!(item.summary, "Texto forte fim");
        assert!(!item.summary.contains("alert"));
    }

    #[test]
    fn escaped_html_in_a_description_becomes_text_too() {
        let xml = rss("<item><title>t</title><link>https://a.example/x</link><description>&lt;p&gt;um &lt;a href=\"javascript:x\"&gt;dois&lt;/a&gt;&lt;/p&gt;</description></item>");
        assert_eq!(parse(xml.as_bytes(), BASE).unwrap().items[0].summary, "um dois");
    }

    #[test]
    fn atom_takes_the_alternate_link_and_prefers_published_over_updated() {
        let xml = r#"<feed xmlns="http://www.w3.org/2005/Atom"><title>Atom</title>
            <entry><title type="html">&lt;b&gt;Um&lt;/b&gt;</title>
            <link rel="self" href="https://a.example/self"/><link href="https://a.example/um"/>
            <id>tag:a,1</id><updated>2024-03-02T00:00:00Z</updated><published>2024-03-01T10:20:30+02:00</published>
            <content type="xhtml"><div xmlns="http://www.w3.org/1999/xhtml"><p>corpo</p></div></content></entry></feed>"#;
        let feed = parse(xml.as_bytes(), BASE).unwrap();
        assert_eq!(feed.title, "Atom");
        let item = &feed.items[0];
        assert_eq!(item.title, "Um");
        assert_eq!(item.url, "https://a.example/um");
        assert_eq!(item.time, 1_709_281_230);
        assert_eq!(item.summary, "corpo");
    }

    #[test]
    fn rdf_items_live_beside_the_channel() {
        let xml = r#"<rdf:RDF xmlns:rdf="http://www.w3.org/1999/02/22-rdf-syntax-ns#"><channel><title>RDF</title></channel>
            <item><title>a</title><link>https://r.example/a</link><dc:date>2024-01-01</dc:date></item></rdf:RDF>"#;
        let feed = parse(xml.as_bytes(), BASE).unwrap();
        assert_eq!((feed.title.as_str(), feed.items.len()), ("RDF", 1));
        assert_eq!(feed.items[0].time, 1_704_067_200);
    }

    #[test]
    fn a_doctype_with_entities_is_never_expanded() {
        let xml = r#"<?xml version="1.0"?>
            <!DOCTYPE rss [ <!ENTITY xxe SYSTEM "file:///C:/Windows/win.ini"> <!ENTITY a "aaaa"> <!ENTITY b "&a;&a;&a;&a;"> ]>
            <rss><channel><title>t &xxe; &b;</title><item><title>i &xxe;</title><link>https://a.example/</link></item></channel></rss>"#;
        let feed = parse(xml.as_bytes(), BASE).unwrap();
        assert_eq!(feed.title, "t &xxe; &b;");
        assert_eq!(feed.items[0].title, "i &xxe;");
        assert!(!feed.title.contains("aaaa") && !feed.title.contains("[fonts]"));
    }

    #[test]
    fn external_and_parameter_entities_in_the_subset_do_not_end_the_declaration_early() {
        let xml = r#"<!DOCTYPE x [ <!ENTITY % p SYSTEM "http://evil.example/x.dtd"> %p; <!ENTITY e "a>b"> ]><rss><channel><title>ok</title></channel></rss>"#;
        assert_eq!(parse(xml.as_bytes(), BASE).unwrap().title, "ok");
    }

    #[test]
    fn only_http_links_survive() {
        let xml = rss(
            "<item><title>a</title><link>javascript:alert(1)</link></item>\
             <item><title>b</title><link>file:///C:/x</link></item>\
             <item><title>c</title><link>https://user:pw@a.example/</link></item>\
             <item><title>d</title><link>http://ok.example/d</link></item>",
        );
        let urls: Vec<String> = parse(xml.as_bytes(), BASE).unwrap().items.into_iter().map(|i| i.url).collect();
        assert_eq!(urls, ["", "", "", "http://ok.example/d"]);
    }

    #[test]
    fn markup_and_bidi_tricks_in_titles_are_removed() {
        let xml = rss("<item><title>&lt;img src=x onerror=1&gt;Oi\u{202E}evil</title><link>https://a.example/</link></item>");
        let title = parse(xml.as_bytes(), BASE).unwrap().items.remove(0).title;
        assert_eq!(title, "Oievil");
    }

    #[test]
    fn items_are_capped_and_long_text_is_cut() {
        let many: String = (0..200).map(|n| format!("<item><title>t{n}</title><link>https://a.example/{n}</link></item>")).collect();
        assert_eq!(parse(rss(&many).as_bytes(), BASE).unwrap().items.len(), MAX_ITEMS);
        let long = "x".repeat(5_000);
        let xml = rss(&format!("<item><title>t</title><link>https://a.example/</link><description>{long}</description></item>"));
        let summary = parse(xml.as_bytes(), BASE).unwrap().items.remove(0).summary;
        assert_eq!(summary.chars().count(), MAX_SUMMARY);
        assert!(summary.ends_with('…'));
    }

    #[test]
    fn size_and_depth_limits_refuse_the_input() {
        assert_eq!(parse(&vec![b'a'; MAX_INPUT + 1], BASE), Err(ParseError::TooBig));
        let deep = format!("<rss>{}", "<a>".repeat(MAX_DEPTH + 10));
        assert_eq!(parse(deep.as_bytes(), BASE), Err(ParseError::Malformed));
    }

    #[test]
    fn things_that_are_not_feeds_are_refused() {
        assert_eq!(parse(b"", BASE), Err(ParseError::NotXml));
        assert_eq!(parse(&[0xFF, 0xFE, b'<', 0], BASE), Err(ParseError::NotXml));
        assert_eq!(parse(b"<html><body>oi</body></html>", BASE), Err(ParseError::NotAFeed));
        assert_eq!(parse(b"<rss><channel><title>x", BASE).map(|f| f.items.len()), Ok(0));
        assert_eq!(parse(b"<rss><!-- sem fim", BASE), Err(ParseError::Malformed));
    }

    #[test]
    fn huge_inputs_with_bad_patterns_stay_linear() {
        let started = std::time::Instant::now();
        let amps = "&".repeat(8_000_000);
        assert_eq!(decode_entities(&amps).len(), amps.len());
        let scripts = "<script>x</script>y".repeat(300_000);
        assert_eq!(strip_markup(&scripts).trim(), "y".repeat(300_000));
        let unclosed = "<script>".repeat(500_000);
        assert_eq!(strip_markup(&unclosed), "");
        let lt = "a < b <".repeat(500_000);
        assert_eq!(strip_markup(&lt), lt);
        assert!(started.elapsed() < std::time::Duration::from_secs(10), "took {:?}", started.elapsed());
    }

    #[test]
    fn one_giant_field_is_cut_at_the_raw_cap_on_a_char_boundary() {
        let started = std::time::Instant::now();
        let body = "é&".repeat(600_000);
        let xml = rss(&format!("<item><title>t</title><link>https://a.example/</link><description>{body}</description></item>"));
        assert!(xml.len() < MAX_INPUT);
        let item = parse(xml.as_bytes(), BASE).unwrap().items.remove(0);
        assert_eq!(item.summary.chars().count(), MAX_SUMMARY);
        let mut reader = Reader::new("", None);
        reader.field = Some((Field::Summary, 0));
        reader.text(&"é".repeat(MAX_RAW_FIELD));
        reader.text("é");
        assert!(reader.buf.len() <= MAX_RAW_FIELD && reader.buf.chars().all(|c| c == 'é'));
        assert!(started.elapsed() < std::time::Duration::from_secs(10));
    }

    #[test]
    fn latin1_documents_are_decoded() {
        let mut xml = br#"<?xml version="1.0" encoding="ISO-8859-1"?><rss><channel><title>Caf"#.to_vec();
        xml.push(0xE9);
        xml.extend_from_slice(b"</title></channel></rss>");
        assert_eq!(parse(&xml, BASE).unwrap().title, "Café");
    }

    #[test]
    fn numeric_entities_decode_and_unknown_ones_stay() {
        assert_eq!(decode_entities("a &#65; &#x42; &amp;amp; &foo; & &#0; &#xD800;"), "a A B &amp; &foo; & &#0; &#xD800;");
    }

    #[test]
    fn dates_in_both_formats() {
        assert_eq!(parse_time("2002-10-02T13:00:00Z"), 1_033_563_600);
        assert_eq!(parse_time("2002-10-02T15:00:00.123+02:00"), 1_033_563_600);
        assert_eq!(parse_time("Wed, 02 Oct 2002 08:00:00 -0500"), 1_033_563_600);
        assert_eq!(parse_time("02 Oct 02 13:00 GMT"), 1_033_563_600);
        assert_eq!(parse_time("2002-10-02"), 1_033_516_800);
        assert_eq!(parse_time("ontem"), 0);
        assert_eq!(parse_time("1960-01-01"), 0);
        assert_eq!(parse_time("2024-13-40"), 0);
    }

    #[test]
    fn the_item_key_is_stable_and_follows_guid_then_link() {
        let a = parse(rss("<item><title>t</title><link>https://a.example/1</link><guid>g</guid></item>").as_bytes(), BASE).unwrap();
        let b = parse(rss("<item><title>outro</title><link>https://a.example/2</link><guid>g</guid></item>").as_bytes(), BASE).unwrap();
        assert_eq!(a.items[0].key, b.items[0].key);
        let c = parse(rss("<item><title>t</title><link>https://a.example/1</link></item>").as_bytes(), BASE).unwrap();
        assert_ne!(a.items[0].key, c.items[0].key);
        assert_eq!(a.items[0].key.len(), 16);
    }
}
