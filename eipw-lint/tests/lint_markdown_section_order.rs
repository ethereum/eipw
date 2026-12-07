/*
 * This Source Code Form is subject to the terms of the Mozilla Public
 * License, v. 2.0. If a copy of the MPL was not distributed with this
 * file, You can obtain one at https://mozilla.org/MPL/2.0/.
 */

mod common;

use common::ExpectReady;
use eipw_lint::lints::markdown::SectionOrder;
use eipw_lint::reporters::Text;
use eipw_lint::Linter;
use pretty_assertions::assert_eq;

#[test]
fn one_extra() {
    let src = r#"---
header: value1
---

## Banana
"#;

    let reports = Linter::<Text<String>>::default()
        .clear_lints()
        .deny("markdown-section-order", SectionOrder(Vec::<&str>::new()))
        .check_slice(None, src)
        .run()
        .expect_ready()
        .unwrap()
        .into_inner();

    assert_eq!(
        reports,
        r#"error[markdown-section-order]: body has extra section(s)
  |
5 | ## Banana
  | ^^^^^^^^^
  |
"#
    );
}

#[test]
fn two_extra() {
    let src = r#"---
header: value1
---

## Foo

## Banana

## Bar
"#;

    let reports = Linter::<Text<String>>::default()
        .clear_lints()
        .deny("markdown-section-order", SectionOrder(vec!["Banana"]))
        .check_slice(None, src)
        .run()
        .expect_ready()
        .unwrap()
        .into_inner();

    assert_eq!(
        reports,
        r#"error[markdown-section-order]: body has extra section(s)
  |
5 | ## Foo
  | ^^^^^^
  |
9 | ## Bar
  | ^^^^^^
  |
"#
    );
}

#[test]
fn out_of_order() {
    let src = r#"---
header: value1
---

## Banana

## Bar

## Foo
"#;

    let reports = Linter::<Text<String>>::default()
        .clear_lints()
        .deny(
            "markdown-section-order",
            SectionOrder(vec!["Foo", "Banana", "Bar"]),
        )
        .check_slice(None, src)
        .run()
        .expect_ready()
        .unwrap()
        .into_inner();

    assert_eq!(
        reports,
        r#"error[markdown-section-order]: section `Banana` is out of order
  |
5 | ## Banana
  | ^^^^^^^^^
  |
  = help: `Banana` should come after `Foo`
"#
    );
}

#[test]
fn out_of_order_with_optional() {
    let src = r#"---
header: value1
---

## Banana

## Bar

## Foo
"#;

    let reports = Linter::<Text<String>>::default()
        .clear_lints()
        .deny(
            "markdown-section-order",
            SectionOrder(vec!["Orange", "Foo", "Pear", "Banana", "Bar"]),
        )
        .check_slice(None, src)
        .run()
        .expect_ready()
        .unwrap()
        .into_inner();

    assert_eq!(
        reports,
        r#"error[markdown-section-order]: section `Banana` is out of order
  |
5 | ## Banana
  | ^^^^^^^^^
  |
  = help: `Banana` should come after `Foo`
"#
    );
}

#[test]
fn valid() {
    let src = r#"---
header: value1
---

## Foo

## Banana

## Bar
"#;

    let reports = Linter::<Text<String>>::default()
        .clear_lints()
        .deny(
            "markdown-section-order",
            SectionOrder(vec!["Foo", "Banana", "Bar"]),
        )
        .check_slice(None, src)
        .run()
        .expect_ready()
        .unwrap()
        .into_inner();

    assert_eq!(reports, "");
}
