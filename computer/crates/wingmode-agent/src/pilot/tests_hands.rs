//! The eyes and hands another program uses: the same rules, and answers it can plan from.

use std::time::Duration;

use wingmode_core::{Foreground, Rect, WindowInfo};
use wingmode_safety::Policy;

use super::hands::{Acted, Hands, Sight};
use super::tests_world::{Desk, Person, White, World, el, opts};
use super::*;

fn mail() -> Desk {
    Desk::new("notepad.exe", "Untitled - Notepad").with(|w| {
        w.snap.elements = vec![el("button", "Send")];
        w.under = Some(el("button", "Send"));
        w.windows = vec![
            window("notepad.exe", "Untitled - Notepad", true),
            window("signal.exe", "Alice", false),
        ];
    })
}

fn window(app: &str, title: &str, front: bool) -> WindowInfo {
    WindowInfo {
        app: app.into(),
        title: title.into(),
        front,
        bounds: Rect::new(0, 0, 800, 600),
        ..WindowInfo::default()
    }
}

fn hands() -> Hands {
    Hands::new(FlightOptions {
        policy: Policy {
            deny: vec!["signal.exe".into()],
            ..Policy::default()
        },
        ..opts()
    })
}

async fn look(h: &mut Hands, desk: &Desk, picture: bool) -> Sight {
    let (mut tree, mut input) = (desk.clone(), desk.clone());
    let mut who = Person::new(false);
    h.look(&mut White::new(), &mut tree, &mut input, &mut who, picture)
        .await
        .unwrap()
}

async fn act(h: &mut Hands, desk: &Desk, who: &mut Person, lines: &str) -> Result<Acted> {
    let (mut tree, mut input) = (desk.clone(), desk.clone());
    h.act(&mut White::new(), &mut tree, &mut input, who, lines)
        .await
}

#[tokio::test]
async fn a_look_lists_controls_and_windows_but_no_private_ones() {
    let desk = mail();
    let seen = look(&mut hands(), &desk, false).await;
    assert!(seen.text.contains("Send"), "{}", seen.text);
    assert!(seen.text.contains("Untitled - Notepad"), "{}", seen.text);
    assert!(!seen.text.contains("Alice"), "{}", seen.text);
    assert!(seen.picture.is_none());

    let seen = look(&mut hands(), &desk, true).await;
    let picture = seen.picture.expect("a screenshot was asked for");
    assert_eq!(&picture.jpeg[..2], [0xff, 0xd8]);
    assert!(
        seen.text
            .contains(&format!("{}x{}", picture.width, picture.height)),
        "{}",
        seen.text
    );
}

#[tokio::test]
async fn a_private_window_in_front_shows_nothing_and_takes_nothing() {
    let desk = mail().with(|w| {
        w.front = Foreground {
            app: "signal.exe".into(),
            title: "Alice".into(),
            ..Foreground::default()
        };
        w.snap.app = "signal.exe".into();
        w.snap.title = "Alice".into();
        w.snap.elements = vec![el("text", "see you at nine")];
    });
    let mut h = hands();
    let seen = look(&mut h, &desk, false).await;
    assert!(seen.text.contains("private"), "{}", seen.text);
    assert!(!seen.text.contains("nine"), "{}", seen.text);
    let done = act(&mut h, &desk, &mut Person::new(true), "type \"hi\"").await;
    assert!(done.unwrap().ended.is_none());
    assert!(desk.log().is_empty(), "{:?}", desk.log());
}

#[tokio::test]
async fn lines_run_and_come_back_as_notes() {
    let desk = Desk::new("notepad.exe", "Untitled - Notepad")
        .with(|w| w.focused = Some(el("document", "Text editor")));
    let mut who = Person::new(false);
    let mut h = hands();
    look(&mut h, &desk, false).await;
    let done = act(&mut h, &desk, &mut who, "type \"hello\"\nkey ctrl+a")
        .await
        .unwrap();
    assert_eq!(desk.log(), ["type hello", "key ctrl+a"]);
    assert_eq!(done.notes.len(), 2, "{:?}", done.notes);
    assert!(done.ended.is_none());
    assert!(who.asked.is_empty());
}

#[tokio::test]
async fn only_the_person_answers_a_hold() {
    let desk = mail();
    let mut h = hands();
    look(&mut h, &desk, false).await;
    let mut who = Person::new(false);
    let done = act(&mut h, &desk, &mut who, "click e1\ntype \"after\"")
        .await
        .unwrap();
    assert_eq!(done.ended, Some(Outcome::Declined));
    assert_eq!(who.asked.len(), 1);
    assert!(desk.log().is_empty(), "{:?}", desk.log());

    let mut who = Person::new(true);
    let done = act(&mut h, &desk, &mut who, "click e1").await.unwrap();
    assert!(done.ended.is_none(), "{done:?}");
    assert_eq!(desk.log(), ["click"]);
}

#[tokio::test]
async fn lines_that_make_no_sense_run_nothing() {
    let desk = mail();
    let mut who = Person::new(true);
    for lines in ["", "please click the button", &"key tab\n".repeat(21)] {
        assert!(
            act(&mut hands(), &desk, &mut who, lines).await.is_err(),
            "{lines:?}"
        );
    }
    assert!(desk.log().is_empty(), "{:?}", desk.log());
}

#[tokio::test]
async fn an_id_from_an_old_look_is_found_again_first() {
    let desk = Desk::new("setup.exe", "Setup").with(|w| {
        w.snap.elements = vec![el("button", "Back")];
    });
    let mut h = hands();
    look(&mut h, &desk, false).await;
    desk.change(|w| w.snap.elements = vec![el("button", "Uninstall")]);
    h.age(Duration::from_secs(60));
    let mut who = Person::new(true);
    let done = act(&mut h, &desk, &mut who, "click e1").await.unwrap();
    assert!(desk.log().is_empty(), "{:?}", desk.log());
    assert!(done.notes[0].contains("gone"), "{:?}", done.notes);
}

#[tokio::test]
async fn what_ran_before_a_failure_is_still_told() {
    let desk = mail().with(|w| w.jammed = true);
    let mut who = Person::new(true);
    let lines = "key tab\nscroll down 3\nkey tab";
    let mut h = hands();
    look(&mut h, &desk, false).await;
    let done = act(&mut h, &desk, &mut who, lines).await.unwrap();
    assert_eq!(done.notes.len(), 2, "{:?}", done.notes);
    assert!(done.notes[1].contains("failed"), "{:?}", done.notes);
    assert_eq!(desk.log(), ["key tab"]);
    let first = act(&mut hands(), &desk, &mut who, "scroll down 3").await;
    assert!(first.is_err());
}

/// A browser in front, and a chat of the person's behind it.
fn browser() -> Desk {
    Desk::new("chrome.exe", "New tab - Google Chrome").with(|w| {
        w.front.handle = 1;
        w.windows = vec![
            WindowInfo {
                handle: 1,
                bounds: Rect::new(0, 0, 400, 600),
                ..window("chrome.exe", "New tab - Google Chrome", true)
            },
            WindowInfo {
                handle: 2,
                bounds: Rect::new(400, 0, 400, 600),
                ..window("slack.exe", "general - Slack", false)
            },
        ];
    })
}

fn chat() -> Foreground {
    Foreground {
        app: "slack.exe".into(),
        title: "general - Slack".into(),
        handle: 2,
        ..Foreground::default()
    }
}

/// Looks at `desk`, lets `then` happen, and runs `lines`: what was done, and the notes.
async fn after(desk: &Desk, then: impl FnOnce(&mut World), lines: &str) -> (Vec<String>, String) {
    let mut h = hands();
    look(&mut h, desk, true).await;
    desk.change(then);
    let done = act(&mut h, desk, &mut Person::new(true), lines).await;
    let done = done.unwrap();
    assert!(done.ended.is_none(), "{done:?}");
    (desk.take_log(), done.notes.join("\n"))
}

#[tokio::test]
async fn keys_do_not_follow_the_person_to_another_window() {
    // They changed windows between two calls.
    for line in ["key ctrl+l", "type \"x\""] {
        let (log, notes) = after(&browser(), |w| w.front = chat(), line).await;
        assert!(log.is_empty(), "{log:?}");
        let why = "chrome.exe is no longer in front, slack.exe is";
        assert!(notes.contains(why), "{notes}");
        assert!(!notes.contains("general"), "{notes}");
    }

    // Between two lines of one call.
    let then = |w: &mut World| w.interrupts = Some((4, chat()));
    let (log, _) = after(&browser(), then, "type \"news\"\nkey enter").await;
    assert_eq!(log, ["type news"]);

    // In the middle of a line. The note tells how much went in, and not what.
    let then = |w: &mut World| w.interrupts = Some((3, chat()));
    let (log, notes) = after(&browser(), then, "type \"my secret\"\nkey enter").await;
    assert_eq!(log, ["type my "]);
    let why = "type \"…\"  # stopped after 3 of 9 characters: chrome.exe is no longer";
    assert!(notes.contains(why), "{notes}");
    assert!(!notes.contains("secret"), "{notes}");
}

#[tokio::test]
async fn keys_wait_until_it_is_known_where_they_go() {
    // Nothing was shown yet.
    let desk = browser();
    let mut who = Person::new(true);
    let done = act(&mut hands(), &desk, &mut who, "type \"x\"").await;
    assert!(done.unwrap().notes[0].contains("Use look or focus first"));
    assert!(desk.log().is_empty(), "{:?}", desk.log());

    // The window did not come forward.
    let lines = "focus \"general - Slack\"\ntype \"x\"";
    let (log, _) = after(&browser(), |w| w.refuses_focus = true, lines).await;
    assert_eq!(log, ["focus general - Slack"]);
    let (log, _) = after(&browser(), |_| {}, lines).await;
    assert_eq!(log, ["focus general - Slack", "type x"]);

    // Something else came up than what was opened.
    let then = |w: &mut World| w.apps = vec![("Notepad", chat())];
    let (log, _) = after(&browser(), then, "open \"Notepad\"\ntype \"x\"").await;
    assert_eq!(log, ["open Notepad"]);
}

#[tokio::test]
async fn a_dialog_of_the_window_takes_its_keys() {
    let then = |w: &mut World| {
        w.owners = vec![(7, 1)];
        let dialog = Foreground {
            app: "chrome.exe".into(),
            title: "Save as".into(),
            handle: 7,
            ..Foreground::default()
        };
        w.interrupts = Some((2, dialog));
    };
    let (log, _) = after(&browser(), then, "type \"news\"").await;
    assert_eq!(log, ["type news"]);
}

#[tokio::test]
async fn a_click_takes_the_keys_to_the_window_under_it() {
    let (log, _) = after(&browser(), |_| {}, "click @600,300\ntype \"x\"").await;
    assert_eq!(log, ["click", "type x"]);
    let (log, _) = after(&browser(), |_| {}, "type @600,300 \"x\"").await;
    assert_eq!(log, ["click", "type x"]);
    // A window that takes no focus, such as the taskbar.
    let then = |w: &mut World| w.windows[1].minor = true;
    let (log, notes) = after(&browser(), then, "type @600,300 \"x\"").await;
    assert_eq!(log, ["click"]);
    assert!(notes.contains("stopped after 0 of 1"), "{notes}");
}

/// A view taken while the windows changed shows neither of them: it is taken again, once.
#[tokio::test]
async fn a_look_that_was_interrupted_is_not_trusted_with_keys() {
    let typed = async |times: usize| {
        let desk = browser().with(|w| {
            let mut fronts = [chat(), w.front.clone()].into_iter().cycle();
            w.flickers = std::iter::from_fn(|| fronts.next()).take(times).collect();
            w.flickers.reverse();
        });
        after(&desk, |_| {}, "type \"x\"").await.0
    };
    assert_eq!(typed(1).await, ["type x"]);
    assert!(typed(2).await.is_empty());
}

/// Looks, then runs `lines` until `stops`: nothing comes after it, and nothing stays held.
async fn stopped(lines: &str, stops: fn(&World, &[String]) -> bool) -> Vec<String> {
    let desk = browser();
    let mut h = hands();
    look(&mut h, &desk, true).await;
    let mut who = Person::new(true);
    let watched = desk.clone();
    who.stops = Some(Box::new(move || {
        let log = watched.log();
        let mut stop = false;
        watched.change(|w| stop = stops(w, &log));
        stop
    }));
    let done = act(&mut h, &desk, &mut who, lines).await.unwrap();
    assert_eq!(done.ended, Some(Outcome::Stopped));
    desk.change(|w| assert!(w.let_go > 0));
    desk.log()
}

#[tokio::test]
async fn a_stop_reaches_into_a_line() {
    let in_a_text = |_: &World, log: &[String]| log == ["type my "];
    let log = stopped("type \"my secret\"\nkey enter", in_a_text).await;
    assert_eq!(log, ["type my "]);

    let after_a_line = |_: &World, log: &[String]| log == ["key tab"];
    let log = stopped("key tab\nkey enter", after_a_line).await;
    assert_eq!(log, ["key tab"]);

    // On the way of the pointer.
    let there = |w: &World, _: &[String]| w.pointer.x > 0;
    for line in [
        "click @100,300",
        "type @100,300 \"x\"",
        "drag @100,300 @200,300",
    ] {
        assert!(stopped(line, there).await.is_empty(), "{line}");
    }
}
