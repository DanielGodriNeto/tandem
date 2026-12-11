//! Reader view. A small script finds the main text of a page and hands back a
//! list of plain blocks (paragraphs, headings, list items, quotes, code,
//! images); this module checks that list. The page's answer is untrusted, so
//! only known block kinds survive, text is capped, images must be `https`,
//! and the UI draws everything with `textContent`, never as HTML.

use serde::Serialize;
use serde_json::Value;

const MAX_BLOCKS: usize = 500;
const MAX_TOTAL_CHARS: usize = 250_000;
const MAX_BLOCK_CHARS: usize = 6_000;
const MAX_TITLE_CHARS: usize = 300;
const MAX_SHORT_CHARS: usize = 120;
const MAX_URL_CHARS: usize = 2_000;
/// Less text than this is not an article.
const MIN_ARTICLE_CHARS: usize = 200;
const WORDS_PER_MINUTE: usize = 220;

/// Finds the article root and lists its blocks. Evaluates to an object
/// `{title, byline, site, lang, blocks:[{t, x} | {t:"img", src, alt}]}`.
pub const SCRIPT: &str = r#"(function(){try{
var BAD=/(^|[\s_-])(comments?|footer|sidebar|nav|menu|promo|advert|ads?|share|social|related|cookie|popup|modal|newsletter|subscribe)([\s_-]|$)/i;
var SKIP='nav,aside,footer,form,script,style,noscript,[hidden],[aria-hidden=true]';
function txt(n){return(n.innerText||n.textContent||'').replace(/\s+/g,' ').trim();}
function meta(k){var m=document.querySelector('meta[property="'+k+'"],meta[name="'+k+'"]');return m&&m.content?m.content.trim():'';}
function direct(el){var s=0,c=el.children;for(var i=0;i<c.length;i++){if(c[i].tagName==='P'){var t=txt(c[i]);if(t.length>60)s+=Math.min(t.length,400);}}return s;}
var root=document.querySelector('article')||document.querySelector('[role=main]')||document.querySelector('main');
if(!root||direct(root)<200&&root.querySelectorAll('p').length<3){
var best=document.body,bs=0,all=document.querySelectorAll('div,section,article,main');
for(var i=0;i<all.length;i++){var sc=direct(all[i]);if(sc>bs){bs=sc;best=all[i];}}
root=best;}
if(!root)return{blocks:[]};
function ignored(el){if(el.closest(SKIP))return true;
for(var n=el;n&&n!==root;n=n.parentElement){if(BAD.test((n.className&&n.className.baseVal===undefined?n.className:'')+' '+(n.id||'')))return true;}
return false;}
var h1=document.querySelector('h1'),h1t=h1?txt(h1):'';
var out=[],total=0,els=root.querySelectorAll('h1,h2,h3,h4,p,li,blockquote,pre,img');
for(var j=0;j<els.length&&out.length<500&&total<250000;j++){
var el=els[j],tag=el.tagName;if(ignored(el))continue;
if(tag==='IMG'){var src=el.currentSrc||el.src||'';var w=el.naturalWidth||parseInt(el.getAttribute('width')||'0',10);
if(/^https:/.test(src)&&w>=200){out.push({t:'img',src:src,alt:(el.alt||'').trim()});}continue;}
if(tag==='BLOCKQUOTE'){if(el.querySelector('p'))continue;var q=txt(el);if(q.length>=20){out.push({t:'quote',x:q});total+=q.length;}continue;}
if(tag==='PRE'){var c=(el.innerText||el.textContent||'').replace(/\s+$/,'');if(c.length>0){out.push({t:'pre',x:c});total+=c.length;}continue;}
var t=txt(el);
if(tag==='P'){if(t.length<25)continue;out.push({t:el.closest('blockquote')?'quote':'p',x:t});}
else if(tag==='LI'){if(t.length<20||el.querySelector('p,li'))continue;out.push({t:'li',x:t});}
else{if(t.length<3||t.length>200||t===h1t)continue;out.push({t:tag==='H1'||tag==='H2'?'h2':'h3',x:t});}
total+=t.length;}
var by=meta('author')||meta('article:author');
if(!by){var b=document.querySelector('[rel=author],.byline,[itemprop=author]');if(b)by=txt(b);}
return{title:meta('og:title')||h1t||document.title||'',byline:by,site:meta('og:site_name')||location.hostname,lang:document.documentElement.lang||'',blocks:out};
}catch(e){return{blocks:[]};}})()"#;

/// One piece of an article, as the UI draws it.
#[derive(Debug, PartialEq, Eq, Serialize)]
#[serde(tag = "t", rename_all = "lowercase")]
pub enum Block {
    H2 { x: String },
    H3 { x: String },
    P { x: String },
    Li { x: String },
    Quote { x: String },
    Pre { x: String },
    Img { src: String, alt: String },
}

/// An article ready for the UI.
#[derive(Debug, PartialEq, Eq, Serialize)]
pub struct Article {
    pub title: String,
    pub byline: String,
    pub site: String,
    pub lang: String,
    pub minutes: usize,
    pub blocks: Vec<Block>,
}

/// Reads the page's answer; `None` when it holds no article.
pub fn parse(json: &str) -> Option<Article> {
    let value: Value = serde_json::from_str(json).ok()?;
    let mut total = 0;
    let mut words = 0;
    let mut blocks = Vec::new();
    for raw in value.get("blocks")?.as_array()?.iter().take(MAX_BLOCKS) {
        if total >= MAX_TOTAL_CHARS {
            break;
        }
        let Some(block) = block_from(raw) else { continue };
        if let Some(text) = text_of(&block) {
            total += text.chars().count();
            words += text.split_whitespace().count();
        }
        blocks.push(block);
    }
    if total < MIN_ARTICLE_CHARS {
        return None;
    }
    Some(Article {
        title: short(&value, "title", MAX_TITLE_CHARS),
        byline: short(&value, "byline", MAX_SHORT_CHARS),
        site: short(&value, "site", MAX_SHORT_CHARS),
        lang: short(&value, "lang", 16),
        minutes: words.div_ceil(WORDS_PER_MINUTE).max(1),
        blocks,
    })
}

pub fn text_of(block: &Block) -> Option<&str> {
    match block {
        Block::H2 { x } | Block::H3 { x } | Block::P { x } | Block::Li { x } | Block::Quote { x } | Block::Pre { x } => Some(x),
        Block::Img { .. } => None,
    }
}

fn block_from(raw: &Value) -> Option<Block> {
    let kind = raw.get("t")?.as_str()?;
    if kind == "img" {
        return image(raw);
    }
    let text = clip(raw.get("x")?.as_str()?, MAX_BLOCK_CHARS);
    if text.trim().is_empty() {
        return None;
    }
    Some(match kind {
        "h2" => Block::H2 { x: text },
        "h3" => Block::H3 { x: text },
        "p" => Block::P { x: text },
        "li" => Block::Li { x: text },
        "quote" => Block::Quote { x: text },
        "pre" => Block::Pre { x: text },
        _ => return None,
    })
}

fn image(raw: &Value) -> Option<Block> {
    let src = raw.get("src")?.as_str()?;
    let plain = src.len() <= MAX_URL_CHARS && src.starts_with("https://") && !src.chars().any(|c| c.is_whitespace() || c.is_control());
    plain.then(|| Block::Img { src: src.to_string(), alt: short(raw, "alt", MAX_SHORT_CHARS) })
}

fn short(value: &Value, key: &str, max: usize) -> String {
    clip(value.get(key).and_then(Value::as_str).unwrap_or("").trim(), max)
}

fn clip(text: &str, max: usize) -> String {
    text.chars().take(max).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn long(word: &str) -> String {
        format!("{word} {}", "texto ".repeat(60))
    }

    fn doc(blocks: Value) -> String {
        serde_json::json!({ "title": "Título", "byline": "Ana", "site": "exemplo.com", "lang": "pt", "blocks": blocks }).to_string()
    }

    #[test]
    fn keeps_known_blocks_in_order() {
        let json = doc(serde_json::json!([
            { "t": "h2", "x": "Começo" },
            { "t": "p", "x": long("um") },
            { "t": "img", "src": "https://a.com/i.png", "alt": "figura" },
            { "t": "quote", "x": "uma citação longa o bastante" },
        ]));
        let article = parse(&json).unwrap();
        assert_eq!(article.title, "Título");
        assert_eq!(article.blocks.len(), 4);
        assert_eq!(article.blocks[0], Block::H2 { x: "Começo".into() });
        assert!(matches!(article.blocks[2], Block::Img { .. }));
    }

    #[test]
    fn drops_unknown_kinds_and_unsafe_images() {
        let json = doc(serde_json::json!([
            { "t": "script", "x": "alert(1)" },
            { "t": "img", "src": "http://a.com/i.png" },
            { "t": "img", "src": "javascript:alert(1)" },
            { "t": "img", "src": "data:image/png;base64,AAAA" },
            { "t": "img", "src": "https://a.com/a b.png" },
            { "t": "p", "x": long("ok") },
            { "t": "p" },
            { "t": "p", "x": "   " },
            "not an object",
        ]));
        let article = parse(&json).unwrap();
        assert_eq!(article.blocks.len(), 1);
    }

    #[test]
    fn short_pages_are_not_articles() {
        assert!(parse(&doc(serde_json::json!([{ "t": "p", "x": "curto" }]))).is_none());
        assert!(parse(&doc(serde_json::json!([]))).is_none());
        assert!(parse("not json").is_none());
        assert!(parse(r#"{"title":"x"}"#).is_none());
    }

    #[test]
    fn caps_blocks_and_text() {
        let many: Vec<Value> = (0..800).map(|_| serde_json::json!({ "t": "p", "x": "a".repeat(10) })).collect();
        let article = parse(&doc(Value::Array(many))).unwrap();
        assert_eq!(article.blocks.len(), MAX_BLOCKS);
        let huge = parse(&doc(serde_json::json!([{ "t": "p", "x": "a".repeat(50_000) }]))).unwrap();
        let Block::P { x } = &huge.blocks[0] else { panic!("paragraph expected") };
        assert_eq!(x.chars().count(), MAX_BLOCK_CHARS);
    }

    #[test]
    fn header_fields_are_cut_and_may_be_missing() {
        let json = serde_json::json!({ "title": "t".repeat(900), "blocks": [{ "t": "p", "x": long("x") }] }).to_string();
        let article = parse(&json).unwrap();
        assert_eq!(article.title.chars().count(), MAX_TITLE_CHARS);
        assert_eq!(article.byline, "");
        assert_eq!(article.site, "");
    }

    #[test]
    fn reading_time_is_at_least_one_minute() {
        let article = parse(&doc(serde_json::json!([{ "t": "p", "x": long("x") }]))).unwrap();
        assert_eq!(article.minutes, 1);
        let many: Vec<Value> = (0..30).map(|_| serde_json::json!({ "t": "p", "x": "palavra ".repeat(100) })).collect();
        assert_eq!(parse(&doc(Value::Array(many))).unwrap().minutes, 14);
    }

    #[test]
    fn serializes_blocks_with_a_kind_tag() {
        let json = serde_json::to_value(Block::Img { src: "https://a.com/i.png".into(), alt: String::new() }).unwrap();
        assert_eq!(json["t"], "img");
        assert_eq!(serde_json::to_value(Block::P { x: "a".into() }).unwrap()["t"], "p");
    }
}
