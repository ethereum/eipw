/*
 * This Source Code Form is subject to the terms of the Mozilla Public
 * License, v. 2.0. If a copy of the MPL was not distributed with this
 * file, You can obtain one at https://mozilla.org/MPL/2.0/.
 */

mod common;

use common::ExpectReady;
use eipw_lint::lints::preamble::Uint;
use eipw_lint::reporters::Text;
use eipw_lint::Linter;
use pretty_assertions::assert_eq;

#[test]
fn valid() {
    let src = r#"---
header: value0
other-header: value
header: value1
foo: bar
eip: 1234
---
hello world"#;

    let reports = Linter::<Text<String>>::default()
        .clear_lints()
        .deny("preamble-eip", Uint("eip"))
        .check_slice(None, src)
        .run()
        .expect_ready()
        .unwrap()
        .into_inner();

    assert_eq!(reports, "");
}

#[test]
fn invalid() {
    let src = r#"---
header: value0
other-header: value
header: value1
foo: bar
eip: -1234
---
hello world"#;

    let reports = Linter::<Text<String>>::default()
        .clear_lints()
        .deny("preamble-eip", Uint("eip"))
        .check_slice(None, src)
        .run()
        .expect_ready()
        .unwrap()
        .into_inner();

    assert_eq!(
        reports,
        r#"error[preamble-eip]: preamble header `eip` must be an unsigned integer
  |
6 | eip: -1234
  |     ^^^^^^ not a non-negative integer
  |
"#
    );
}

#[test]
fn unicode() {
    let src = r#"---
header: value0
other-header: value
header: value1
foo: bar
eip: 1é234
---
hello world"#;

    let reports = Linter::<Text<String>>::default()
        .clear_lints()
        .deny("preamble-eip", Uint("eip"))
        .check_slice(None, src)
        .run()
        .expect_ready()
        .unwrap()
        .into_inner();

    assert_eq!(
        reports,
        r#"error[preamble-eip]: preamble header `eip` must be an unsigned integer
  |
6 | eip: 1é234
  |     ^^^^^^ not a non-negative integer
  |
"#
    );
}
