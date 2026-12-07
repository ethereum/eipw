/*
 * This Source Code Form is subject to the terms of the Mozilla Public
 * License, v. 2.0. If a copy of the MPL was not distributed with this
 * file, You can obtain one at https://mozilla.org/MPL/2.0/.
 */

mod common;

use common::ExpectReady;
use eipw_lint::lints::preamble::Author;
use eipw_lint::reporters::Text;
use eipw_lint::Linter;
use pretty_assertions::assert_eq;

#[test]
fn unicode_invalid() {
    let src = r#"---
header: Bánana (
---
hello world"#;

    let reports = Linter::<Text<String>>::default()
        .clear_lints()
        .deny("preamble-author", Author("header"))
        .check_slice(None, src)
        .run()
        .expect_ready()
        .unwrap()
        .into_inner();

    assert_eq!(
        reports,
        r#"error[preamble-author]: authors in the preamble must match the expected format
  |
2 | header: Bánana (
  |        ^^^^^^^^^ unrecognized author
  |
  = help: Try `Random J. User (@username) <test@example.com>` for an author with a GitHub username plus email.
  = help: Try `Random J. User (@username)` for an author with a GitHub username.
  = help: Try `Random J. User <test@example.com>` for an author with an email.
  = help: Try `Random J. User` for an author without contact information.
error[preamble-author]: preamble header `header` must contain at least one GitHub username
  |
2 | header: Bánana (
  |
"#,
    );
}

#[test]
fn one_invalid() {
    let src = r#"---
header: Foo (
---
hello world"#;

    let reports = Linter::<Text<String>>::default()
        .clear_lints()
        .deny("preamble-author", Author("header"))
        .check_slice(None, src)
        .run()
        .expect_ready()
        .unwrap()
        .into_inner();

    assert_eq!(
        reports,
        r#"error[preamble-author]: authors in the preamble must match the expected format
  |
2 | header: Foo (
  |        ^^^^^^ unrecognized author
  |
  = help: Try `Random J. User (@username) <test@example.com>` for an author with a GitHub username plus email.
  = help: Try `Random J. User (@username)` for an author with a GitHub username.
  = help: Try `Random J. User <test@example.com>` for an author with an email.
  = help: Try `Random J. User` for an author without contact information.
error[preamble-author]: preamble header `header` must contain at least one GitHub username
  |
2 | header: Foo (
  |
"#,
    );
}

#[test]
fn invalid_last() {
    let src = r#"---
header: User (@user), Foo (
---
hello world"#;

    let reports = Linter::<Text<String>>::default()
        .clear_lints()
        .deny("preamble-author", Author("header"))
        .check_slice(None, src)
        .run()
        .expect_ready()
        .unwrap()
        .into_inner();

    assert_eq!(
        reports,
        r#"error[preamble-author]: authors in the preamble must match the expected format
  |
2 | header: User (@user), Foo (
  |                      ^^^^^^ unrecognized author
  |
  = help: Try `Random J. User (@username) <test@example.com>` for an author with a GitHub username plus email.
  = help: Try `Random J. User (@username)` for an author with a GitHub username.
  = help: Try `Random J. User <test@example.com>` for an author with an email.
  = help: Try `Random J. User` for an author without contact information.
"#,
    );
}

#[test]
fn invalid_first() {
    let src = r#"---
header: Foo (, User (@user)
---
hello world"#;

    let reports = Linter::<Text<String>>::default()
        .clear_lints()
        .deny("preamble-author", Author("header"))
        .check_slice(None, src)
        .run()
        .expect_ready()
        .unwrap()
        .into_inner();

    assert_eq!(
        reports,
        r#"error[preamble-author]: authors in the preamble must match the expected format
  |
2 | header: Foo (, User (@user)
  |        ^^^^^^ unrecognized author
  |
  = help: Try `Random J. User (@username) <test@example.com>` for an author with a GitHub username plus email.
  = help: Try `Random J. User (@username)` for an author with a GitHub username.
  = help: Try `Random J. User <test@example.com>` for an author with an email.
  = help: Try `Random J. User` for an author without contact information.
"#,
    );
}

#[test]
fn only_email() {
    let src = r#"---
header: Foo <test@example.com>
---
hello world"#;

    let reports = Linter::<Text<String>>::default()
        .clear_lints()
        .deny("preamble-author", Author("header"))
        .check_slice(None, src)
        .run()
        .expect_ready()
        .unwrap()
        .into_inner();

    assert_eq!(
        reports,
        r#"error[preamble-author]: preamble header `header` must contain at least one GitHub username
  |
2 | header: Foo <test@example.com>
  |
"#,
    );
}

#[test]
fn valid() {
    let src = r#"---
header: Foo <test@example.com>, Bar (@bar), Random J. User
---
hello world"#;

    let reports = Linter::<Text<String>>::default()
        .clear_lints()
        .deny("preamble-author", Author("header"))
        .check_slice(None, src)
        .run()
        .expect_ready()
        .unwrap()
        .into_inner();

    assert_eq!(reports, "");
}

#[test]
fn valid_dual() {
    let src = r#"---
header: Foo (@Foo) <test@example.com>, Bar (@bar), Random J. User
---
hello world"#;

    let reports = Linter::<Text<String>>::default()
        .clear_lints()
        .deny("preamble-author", Author("header"))
        .check_slice(None, src)
        .run()
        .expect_ready()
        .unwrap()
        .into_inner();

    assert_eq!(reports, "");
}
