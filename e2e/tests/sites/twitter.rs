use anyhow::Result;
use expand_everything_e2e::userscript::CLICKED_TEXTS;
use expand_everything_e2e::{wait_for, with_login};
use serde::Deserialize;
use serde::de::DeserializeOwned;
use std::fmt::Debug;
use std::time::Duration;

/// A post whose conversation has 5 "Show replies" buttons, each of which
/// stands for replies (to other replies) that X hides, among the replies that
/// X shows without scrolling.
const HIDDEN_REPLIES_POST: &str = "https://x.com/AChillGhost/status/1761774191920005343";

/// A post whose conversation has two long replies, each of which X cuts off
/// above a "Show more" button, between 4500 and 6000 CSS pixels below the top
/// of the page.
const LONG_REPLIES_POST: &str = "https://x.com/ledwards/status/1916218168626012356";

/// A post (which replies to no other post) whose picture its author flagged
/// as sensitive. For an account whose setting "Display media that may
/// contain sensitive content" is off, X blurs the picture, and covers it with
/// "Content warning: Sensitive content" and a "Show" button. A click on
/// "Show" removes the blur and the cover, and adds a "Hide" button.
const FLAGGED_PICTURE_POST: &str = "https://x.com/KalebPrime/status/1486262773743038464";

/// A post at the end of whose conversation, below about 4500 CSS pixels of
/// replies, X hides the replies that it deems probable spam, below a "Show
/// probable spam" button. A click on that button replaces the button with
/// a "Probable spam" heading, below which X shows those replies.
const PROBABLE_SPAM_POST: &str = FLAGGED_PICTURE_POST;

/// How far [`long_replies_are_expanded`] scrolls down at least, in CSS
/// pixels: far enough to pass both long replies of [`LONG_REPLIES_POST`],
/// even after the replies that "Show replies" above them shows have pushed
/// them down.
const LONG_REPLIES_DEPTH: u32 = 8000;

/// A JavaScript expression that is truthy once the page shows that the
/// cookies log in: once it has the button that opens the menu of the user's
/// account.
const LOGGED_IN: &str = r#"document.querySelector('button[aria-label="Account menu"]')"#;

/// A JavaScript function that takes a text, and returns how many `button`
/// elements on the page have that text (after trimming).
const BUTTONS_WITH_TEXT: &str = r#"((text) => [...document.querySelectorAll("button")].filter((b) => b.innerText.trim() === text).length)"#;

/// Load `url` logged in to X (see [`with_login`]), and then wait (see
/// [`wait_for`]) until `done` has held for 3 seconds for the value of the
/// JavaScript `expression`.
///
/// `what` describes what is awaited, for the error message. `timeout` is
/// how long to wait once the page shows that the cookies log in.
///
/// Returns an error if the page doesn't open, doesn't show that the cookies
/// log in, or doesn't satisfy `done` in time.
async fn check<T: DeserializeOwned + Debug>(
    url: &str,
    what: &str,
    expression: &str,
    timeout: Duration,
    done: impl Fn(&T) -> bool,
) -> Result<()> {
    with_login("twitter", url, LOGGED_IN, async |tab| {
        wait_for(tab, what, expression, timeout, Duration::from_secs(3), done).await?;
        Ok(())
    })
    .await
}

#[tokio::test]
#[ignore = "needs a login (see `with_login`)"]
async fn hidden_replies_are_shown() -> Result<()> {
    #[derive(Debug, Deserialize)]
    struct Page {
        /// How many "Show replies" buttons the page has.
        show_replies: usize,
        /// The texts of the userscript's clicks (see [`CLICKED_TEXTS`]).
        clicked: Vec<String>,
    }
    let expression = format!(
        r#"({{
            show_replies: {BUTTONS_WITH_TEXT}("Show replies"),
            clicked: {CLICKED_TEXTS},
        }})"#
    );
    check(
        HIDDEN_REPLIES_POST,
        "the userscript to click \"Show replies\" until none is left",
        &expression,
        Duration::from_secs(30),
        |p: &Page| p.show_replies == 0 && p.clicked.iter().any(|text| text == "Show replies"),
    )
    .await
}

#[tokio::test]
#[ignore = "needs a login (see `with_login`)"]
async fn probable_spam_is_shown() -> Result<()> {
    #[derive(Debug, Deserialize)]
    struct Page {
        /// How many "Show probable spam" buttons the page has.
        show_spam: usize,
        /// How many rows of the conversation below the "Probable spam"
        /// heading (and above the next heading, if any) show a reply.
        spam: usize,
        /// The texts of the userscript's clicks (see [`CLICKED_TEXTS`]).
        clicked: Vec<String>,
    }
    // X shows the end of the conversation only once it is near the
    // viewport, so each evaluation asks to scroll to the bottom of the page,
    // until the "Probable spam" heading exists. From then on, it scrolls the
    // heading into view, so that X keeps the heading and the spam below it in
    // the DOM.
    let expression = format!(
        r#"(() => {{
            const rows = [...document.querySelectorAll("main li[data-index]")];
            const heading_text = (row) => row.querySelector("h2")?.innerText.trim() ?? null;
            const spam_heading = rows.find((row) => heading_text(row) === "Probable spam");
            if (spam_heading === undefined) {{
                window.scrollTo(0, document.documentElement.scrollHeight);
            }} else {{
                spam_heading.scrollIntoView();
            }}
            const shown = {{ visibilityProperty: true, opacityProperty: true }};
            let section = null;
            let spam = 0;
            for (const row of rows) {{
                if (heading_text(row) !== null) {{
                    section = heading_text(row);
                }} else if (section === "Probable spam" && row.querySelector("article")?.checkVisibility(shown)) {{
                    spam++;
                }}
            }}
            return {{
                show_spam: {BUTTONS_WITH_TEXT}("Show probable spam"),
                spam,
                clicked: {CLICKED_TEXTS},
            }};
        }})()"#
    );
    check(
        PROBABLE_SPAM_POST,
        "the userscript to click \"Show probable spam\", and the page to show at least one reply below \"Probable spam\" (and no \"Show probable spam\" button)",
        &expression,
        Duration::from_secs(60),
        |p: &Page| {
            p.show_spam == 0
                && p.spam > 0
                && p.clicked.iter().any(|text| text == "Show probable spam")
        },
    )
    .await
}

#[tokio::test]
#[ignore = "needs a login (see `with_login`)"]
async fn long_replies_are_expanded() -> Result<()> {
    #[derive(Debug, Deserialize)]
    struct Page {
        /// How far the page is scrolled down, in CSS pixels.
        scroll_y: f64,
        /// How many "Show more" buttons the page's posts have.
        show_more: usize,
        /// The texts of the userscript's clicks (see [`CLICKED_TEXTS`]).
        clicked: Vec<String>,
    }
    // X keeps only the replies near the viewport in the DOM, so a "Show more"
    // that the userscript misses must stop the scrolling (instead of leaving
    // the DOM): an evaluation scrolls half a screen further down only if the
    // page has no "Show more" button, until LONG_REPLIES_DEPTH.
    let expression = format!(
        r#"(() => {{
            const show_more = [...document.querySelectorAll("article button")].filter((b) => b.innerText.trim() === "Show more").length;
            if (show_more === 0 && window.scrollY < {LONG_REPLIES_DEPTH}) {{
                window.scrollBy(0, window.innerHeight / 2);
            }}
            return {{
                scroll_y: window.scrollY,
                show_more,
                clicked: {CLICKED_TEXTS},
            }};
        }})()"#
    );
    check(
        LONG_REPLIES_POST,
        &format!(
            "the userscript to click \"Show more\" on every long reply in the top \
             {LONG_REPLIES_DEPTH} CSS pixels of the page"
        ),
        &expression,
        Duration::from_secs(30),
        |p: &Page| {
            p.scroll_y >= f64::from(LONG_REPLIES_DEPTH)
                && p.show_more == 0
                && p.clicked.iter().any(|text| text == "Show more")
        },
    )
    .await
}

#[tokio::test]
#[ignore = "needs a login (see `with_login`), to an account whose setting \"Display media that may contain sensitive content\" is off"]
async fn flagged_picture_is_shown() -> Result<()> {
    #[derive(Debug, Deserialize)]
    struct Page {
        /// How many pictures the post has.
        pictures: usize,
        /// How many of those pictures are blurred.
        blurred: usize,
        /// How many content warnings the post shows.
        warnings: usize,
        /// How many "Hide" buttons the post has, which X adds only once
        /// "Show" on the post's own content warning has been clicked.
        hide_buttons: usize,
        /// The texts of the userscript's clicks (see [`CLICKED_TEXTS`]).
        clicked: Vec<String>,
    }
    // The page's first article is the post, because the post replies to no
    // other post. X blurs a picture with a `filter` on one of the ancestors
    // of the picture's `img`.
    let expression = format!(
        r#"(() => {{
            const post = document.querySelector("article");
            const pictures = [...(post?.querySelectorAll('img[src^="https://pbs.twimg.com/media/"]') ?? [])];
            const blurred = (picture) => {{
                for (let e = picture; e !== null; e = e.parentElement) {{
                    if (getComputedStyle(e).filter.includes("blur(")) {{
                        return true;
                    }}
                }}
                return false;
            }};
            const shown = {{ visibilityProperty: true, opacityProperty: true }};
            return {{
                pictures: pictures.length,
                blurred: pictures.filter(blurred).length,
                warnings: [...(post?.querySelectorAll("div") ?? [])].filter((d) => d.childElementCount === 0 && d.innerText.startsWith("Content warning:") && d.checkVisibility(shown)).length,
                hide_buttons: [...(post?.querySelectorAll("button") ?? [])].filter((b) => b.innerText.trim() === "Hide").length,
                clicked: {CLICKED_TEXTS},
            }};
        }})()"#
    );
    with_login("twitter", FLAGGED_PICTURE_POST, LOGGED_IN, async |tab| {
        // With the setting on, X shows the picture without a content warning.
        wait_for(
            tab,
            "the userscript to click \"Show\" on the post's content warning, and the page to show \
             the picture unblurred (the account's setting \"Display media that may contain \
             sensitive content\", at https://x.com/settings/content_you_see, must be off for this \
             test)",
            &expression,
            Duration::from_secs(30),
            Duration::from_secs(3),
            |p: &Page| {
                p.pictures > 0
                    && p.blurred == 0
                    && p.warnings == 0
                    && p.hide_buttons == 1
                    && p.clicked.iter().any(|text| text == "Show")
            },
        )
        .await?;
        Ok(())
    })
    .await
}
