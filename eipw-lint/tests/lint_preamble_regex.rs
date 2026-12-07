/*
 * This Source Code Form is subject to the terms of the Mozilla Public
 * License, v. 2.0. If a copy of the MPL was not distributed with this
 * file, You can obtain one at https://mozilla.org/MPL/2.0/.
 */

mod common;

use common::ExpectReady;
use eipw_lint::lints::preamble::regex::{Mode, Regex};
use eipw_lint::reporters::Text;
use eipw_lint::Linter;
use pretty_assertions::assert_eq;

#[test]
fn unicode() {
    let src = r#"---
header: áa
---
hello world"#;

    let reports = Linter::<Text<String>>::default()
        .clear_lints()
        .deny(
            "preamble-regex",
            Regex {
                mode: Mode::Excludes,
                pattern: "áa",
                message: "bloop",
                name: "header",
            },
        )
        .check_slice(None, src)
        .run()
        .expect_ready()
        .unwrap()
        .into_inner();

    assert_eq!(
        reports,
        r#"error[preamble-regex]: bloop
  |
2 | header: áa
  |        ^^^ prohibited pattern was matched
  |
  = info: the pattern in question: `áa`
"#,
    );
}

#[test]
fn exclude_present() {
    let src = r#"---
header: aa
---
hello world"#;

    let reports = Linter::<Text<String>>::default()
        .clear_lints()
        .deny(
            "preamble-regex",
            Regex {
                mode: Mode::Excludes,
                pattern: "aa",
                message: "bloop",
                name: "header",
            },
        )
        .check_slice(None, src)
        .run()
        .expect_ready()
        .unwrap()
        .into_inner();

    assert_eq!(
        reports,
        r#"error[preamble-regex]: bloop
  |
2 | header: aa
  |        ^^^ prohibited pattern was matched
  |
  = info: the pattern in question: `aa`
"#,
    );
}

#[test]
fn exclude_absent() {
    let src = r#"---
header: bb
---
hello world"#;

    let reports = Linter::<Text<String>>::default()
        .clear_lints()
        .deny(
            "preamble-regex",
            Regex {
                mode: Mode::Excludes,
                pattern: "aa",
                message: "bloop",
                name: "header",
            },
        )
        .check_slice(None, src)
        .run()
        .expect_ready()
        .unwrap()
        .into_inner();

    assert_eq!(reports, "");
}

#[test]
fn include_missing() {
    let src = r#"---
header: bb
---
hello world"#;

    let reports = Linter::<Text<String>>::default()
        .clear_lints()
        .deny(
            "preamble-regex",
            Regex {
                mode: Mode::Includes,
                pattern: "aa",
                message: "bloop",
                name: "header",
            },
        )
        .check_slice(None, src)
        .run()
        .expect_ready()
        .unwrap()
        .into_inner();

    assert_eq!(
        reports,
        r#"error[preamble-regex]: bloop
  |
2 | header: bb
  |        ^^^ required pattern was not matched
  |
  = info: the pattern in question: `aa`
"#,
    );
}

#[test]
fn include_present() {
    let src = r#"---
header: bb
---
hello world"#;

    let reports = Linter::<Text<String>>::default()
        .clear_lints()
        .deny(
            "preamble-regex",
            Regex {
                mode: Mode::Includes,
                pattern: "bb",
                message: "bloop",
                name: "header",
            },
        )
        .check_slice(None, src)
        .run()
        .expect_ready()
        .unwrap()
        .into_inner();

    assert_eq!(reports, "");
}
