/*
 * This Source Code Form is subject to the terms of the Mozilla Public
 * License, v. 2.0. If a copy of the MPL was not distributed with this
 * file, You can obtain one at https://mozilla.org/MPL/2.0/.
 */

mod common;

use common::ExpectReady;
use eipw_lint::lints::preamble::RequiredIfEq;
use eipw_lint::reporters::Text;
use eipw_lint::Linter;
use pretty_assertions::assert_eq;

#[test]
fn without_when_or_then() {
    let src = r#"---
header: value1
---
hello world"#;

    let reports = Linter::<Text<String>>::default()
        .clear_lints()
        .deny(
            "req-if-eq",
            RequiredIfEq {
                when: "when",
                equals: "equals",
                then: "then",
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
fn without_when_with_then_unicode() {
    let src = r#"---
header: válue1
then: féé
---
hello world"#;

    let reports = Linter::<Text<String>>::default()
        .clear_lints()
        .deny(
            "req-if-eq",
            RequiredIfEq {
                when: "when",
                equals: "equals",
                then: "then",
            },
        )
        .check_slice(None, src)
        .run()
        .expect_ready()
        .unwrap()
        .into_inner();

    assert_eq!(
        reports,
        r#"error[req-if-eq]: preamble header `then` is only allowed when `when` is `equals`
  |
3 | then: féé
  | ^^^^^^^^^ defined here
  |
"#
    );
}

#[test]
fn without_when_with_then() {
    let src = r#"---
header: value1
then: foo
---
hello world"#;

    let reports = Linter::<Text<String>>::default()
        .clear_lints()
        .deny(
            "req-if-eq",
            RequiredIfEq {
                when: "when",
                equals: "equals",
                then: "then",
            },
        )
        .check_slice(None, src)
        .run()
        .expect_ready()
        .unwrap()
        .into_inner();

    assert_eq!(
        reports,
        r#"error[req-if-eq]: preamble header `then` is only allowed when `when` is `equals`
  |
3 | then: foo
  | ^^^^^^^^^ defined here
  |
"#
    );
}

#[test]
fn when_not_equal_with_then_unicode() {
    let src = r#"---
when: bár
header: valué1
then: féé
---
hello world"#;

    let reports = Linter::<Text<String>>::default()
        .clear_lints()
        .deny(
            "req-if-eq",
            RequiredIfEq {
                when: "when",
                equals: "equals",
                then: "then",
            },
        )
        .check_slice(None, src)
        .run()
        .expect_ready()
        .unwrap()
        .into_inner();

    assert_eq!(
        reports,
        r#"error[req-if-eq]: preamble header `then` is only allowed when `when` is `equals`
  |
2 | when: bár
  | --------- info: unless equal to `equals`
  |
4 | then: féé
  | ^^^^^^^^^ remove this
  |
"#
    );
}

#[test]
fn when_not_equal_with_then() {
    let src = r#"---
when: bar
header: value1
then: foo
---
hello world"#;

    let reports = Linter::<Text<String>>::default()
        .clear_lints()
        .deny(
            "req-if-eq",
            RequiredIfEq {
                when: "when",
                equals: "equals",
                then: "then",
            },
        )
        .check_slice(None, src)
        .run()
        .expect_ready()
        .unwrap()
        .into_inner();

    assert_eq!(
        reports,
        r#"error[req-if-eq]: preamble header `then` is only allowed when `when` is `equals`
  |
2 | when: bar
  | --------- info: unless equal to `equals`
  |
4 | then: foo
  | ^^^^^^^^^ remove this
  |
"#
    );
}

#[test]
fn when_equal_with_then() {
    let src = r#"---
when: equals
header: value1
then: foo
---
hello world"#;

    let reports = Linter::<Text<String>>::default()
        .clear_lints()
        .deny(
            "req-if-eq",
            RequiredIfEq {
                when: "when",
                equals: "equals",
                then: "then",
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
fn when_equal_without_then() {
    let src = r#"---
when: equals
header: value1
---
hello world"#;

    let reports = Linter::<Text<String>>::default()
        .clear_lints()
        .deny(
            "req-if-eq",
            RequiredIfEq {
                when: "when",
                equals: "equals",
                then: "then",
            },
        )
        .check_slice(None, src)
        .run()
        .expect_ready()
        .unwrap()
        .into_inner();

    assert_eq!(
        reports,
        r#"error[req-if-eq]: preamble header `then` is required when `when` is `equals`
  |
2 | when: equals
  | ------------ info: defined here
  |
"#
    );
}
