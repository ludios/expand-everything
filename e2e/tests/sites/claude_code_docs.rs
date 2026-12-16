use anyhow::{Result, ensure};
use expand_everything_e2e::userscript::{CLICKED_TEXTS, OBSERVING, Start};
use expand_everything_e2e::{open, wait_for, with_chrome, with_chrome_starting};
use serde::Deserialize;
use std::time::Duration;
use zendriver::Tab;

/// The changelog of Claude Code, which puts most of each version's changes in
/// a `<details>` whose `<summary>` says "Show N improvements" or "Show N bug
/// fixes" while it is closed, and "Hide ..." while it is open.
const CHANGELOG: &str = "https://code.claude.com/docs/en/changelog";

/// Another page of the documentation, whose navigation links to
/// [`CHANGELOG`]. Following the link replaces the page's content without
/// loading a new page.
const OVERVIEW: &str = "https://code.claude.com/docs/en/overview";

/// A CSS selector for the link to [`CHANGELOG`].
const CHANGELOG_LINK: &str = r#"a[href="/docs/en/changelog"]"#;

/// A link to version 2.1.0 in [`CHANGELOG`], below more than 250
/// `<details>`.
const VERSION_LINK: &str = "https://code.claude.com/docs/en/changelog#2-1-0";

/// What a test waits for.
#[derive(Debug, Deserialize)]
struct Page {
    /// How many `<details>` of the changelog the page has.
    details: usize,
    /// How many of the [`Page::details`] are closed.
    closed: usize,
    /// How many of the [`Page::details`] have a `<summary>` that doesn't
    /// start with "Hide".
    not_saying_hide: usize,
    /// Whether the window shows the top of the element that the address's
    /// #fragment names, or `None` if the address doesn't have a #fragment.
    fragment_in_window: Option<bool>,
    /// The texts of the userscript's clicks (see [`CLICKED_TEXTS`]).
    clicked: Vec<String>,
    /// Whether the userscript's `MutationObserver` is observing the page
    /// (see [`OBSERVING`]).
    observing: bool,
}

impl Page {
    /// Whether the page has a `<details>` of the changelog, and has every one
    /// open and saying "Hide", after the userscript clicked a "Show ...".
    fn expanded(&self) -> bool {
        self.details > 0
            && self.closed == 0
            && self.not_saying_hide == 0
            && self.clicked.iter().any(|text| text.starts_with("Show "))
    }
}

/// A JavaScript expression for the [`Page`].
fn page_expression() -> String {
    format!(
        r#"(() => {{
            const details = [...document.querySelectorAll("details.expandable")];
            const fragment_top = document.getElementById(decodeURIComponent(location.hash.slice(1)))?.getBoundingClientRect().top;
            return {{
                details: details.length,
                closed: details.filter((d) => !d.open).length,
                not_saying_hide: details.filter((d) => !d.querySelector(":scope > summary").textContent.startsWith("Hide")).length,
                fragment_in_window: location.hash ? fragment_top >= 0 && fragment_top < innerHeight : null,
                clicked: {CLICKED_TEXTS},
                observing: {OBSERVING},
            }};
        }})()"#
    )
}

/// Wait until `done` has been true of the [`Page`] in `tab` for 2 seconds in
/// a row.
///
/// `what` describes what `done` waits for, for the error message.
///
/// Returns that [`Page`], or an error if 30 seconds elapse first.
async fn expect(tab: &Tab, what: &str, done: impl Fn(&Page) -> bool) -> Result<Page> {
    wait_for(
        tab,
        what,
        &page_expression(),
        Duration::from_secs(30),
        Duration::from_secs(2),
        done,
    )
    .await
}

/// Wait until the userscript has opened every `<details>` of the changelog in
/// `tab` (see [`Page::expanded`]).
///
/// Returns the [`Page`], or an error if 30 seconds elapse first.
async fn expect_expanded(tab: &Tab) -> Result<Page> {
    expect(
        tab,
        "every <details> of the changelog to be open and to say \"Hide\", after the userscript \
         clicked \"Show ...\"",
        Page::expanded,
    )
    .await
}

#[tokio::test]
async fn changelog_details_are_opened() -> Result<()> {
    with_chrome(async |browser| {
        let tab = open(browser, CHANGELOG).await?;
        expect_expanded(&tab).await?;
        Ok(())
    })
    .await
}

#[tokio::test]
async fn changelog_details_are_opened_after_following_a_link_to_the_changelog() -> Result<()> {
    with_chrome(async |browser| {
        let tab = open(browser, OVERVIEW).await?;
        // A click on the link before React has hydrated it loads the
        // changelog as a new page.
        wait_for(
            &tab,
            "React to hydrate a link to the changelog",
            &format!(
                r#"Object.keys(document.querySelector('{CHANGELOG_LINK}') ?? {{}}).some((key) => key.startsWith("__reactProps$"))"#
            ),
            Duration::from_secs(30),
            Duration::ZERO,
            |hydrated: &bool| *hydrated,
        )
        .await?;
        tab.evaluate_main::<bool>(format!(
            r#"(() => {{
                window.e2e_before_link = true;
                document.querySelector('{CHANGELOG_LINK}').click();
                return true;
            }})()"#
        ))
        .await?;
        expect_expanded(&tab).await?;
        let same_document: bool = tab
            .evaluate_main("window.e2e_before_link === true")
            .await?;
        ensure!(same_document, "the link loaded the changelog as a new page");
        Ok(())
    })
    .await
}

#[tokio::test]
async fn changelog_details_closed_by_the_user_stay_closed() -> Result<()> {
    with_chrome(async |browser| {
        let tab = open(browser, CHANGELOG).await?;
        expect_expanded(&tab).await?;
        // Closing a <details> changes only attributes and the data of text
        // nodes, which the userscript's `MutationObserver` ignores, so the
        // test also adds an element, to make the userscript look at the page
        // again (while it is still observing).
        tab.evaluate_main::<bool>(
            r#"(() => {
                document.querySelector("details.expandable > summary").click();
                document.body.append(document.createElement("span"));
                return true;
            })()"#,
        )
        .await?;
        expect(
            &tab,
            "the one <details> that the test closed to stay closed and say \"Show\", while the \
             userscript observes the page",
            |p| p.observing && p.closed == 1 && p.not_saying_hide == 1,
        )
        .await?;
        Ok(())
    })
    .await
}

#[tokio::test]
async fn version_linked_to_stays_in_the_window_with_a_userscript_that_starts_after_the_load_event()
-> Result<()> {
    // Until the page's load event, Chrome itself keeps the version in the
    // window, so only <details> that a userscript opens later can move it out.
    with_chrome_starting(Start::AfterLoad, async |browser| {
        let tab = open(browser, VERSION_LINK).await?;
        expect(
            &tab,
            "every <details> of the changelog to be open and to say \"Hide\", after the userscript \
             clicked \"Show ...\", with the version that the link names still in the window",
            |p| p.expanded() && p.fragment_in_window == Some(true),
        )
        .await?;
        Ok(())
    })
    .await
}
