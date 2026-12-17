/*
 * This Source Code Form is subject to the terms of the Mozilla Public
 * License, v. 2.0. If a copy of the MPL was not distributed with this
 * file, You can obtain one at https://mozilla.org/MPL/2.0/.
 */

use eipw_lint::fetch::Fetch;
use eipw_lint::lints::preamble::RequiresCycle;
use eipw_lint::reporters::Text;
use eipw_lint::Linter;
use pretty_assertions::assert_eq;

use std::collections::HashMap;
use std::future::Future;
use std::path::{Path, PathBuf};
use std::pin::Pin;

struct MemoryFetch(HashMap<&'static str, String>);

impl Fetch for MemoryFetch {
    fn fetch(
        &self,
        path: PathBuf,
    ) -> Pin<Box<dyn Future<Output = Result<String, std::io::Error>>>> {
        let result = match self.0.get(path.to_string_lossy().as_ref()) {
            Some(content) => Ok(content.clone()),
            None => Err(std::io::ErrorKind::NotFound.into()),
        };
        Box::pin(std::future::ready(result))
    }
}

async fn lint(files: &[(&'static str, &str)], origin: &'static str) -> String {
    Linter::<Text<String>>::default()
        .clear_lints()
        .deny(
            "preamble-requires-cycle",
            RequiresCycle {
                requires: "requires",
            },
        )
        .set_fetch(MemoryFetch(
            files
                .iter()
                .map(|(path, content)| (*path, (*content).to_owned()))
                .collect(),
        ))
        .check_file(Path::new(origin))
        .run()
        .await
        .unwrap()
        .into_inner()
}

#[tokio::test]
async fn no_cycle() {
    let reports = lint(
        &[
            (
                "eip-1.md",
                r#"---
eip: 1
requires: 2
---
hello world"#,
            ),
            (
                "eip-2.md",
                r#"---
eip: 2
requires: 3
---
hello world"#,
            ),
            (
                "eip-3.md",
                r#"---
eip: 3
---
hello world"#,
            ),
        ],
        "eip-1.md",
    )
    .await;

    assert_eq!(reports, "");
}

#[tokio::test]
async fn two_node_cycle() {
    let reports = lint(
        &[
            (
                "eip-1.md",
                r#"---
eip: 1
requires: 2
---
hello world"#,
            ),
            (
                "eip-2.md",
                r#"---
eip: 2
requires: 1
---
hello world"#,
            ),
        ],
        "eip-1.md",
    )
    .await;

    assert_eq!(
        reports,
        r#"error[preamble-requires-cycle]: preamble header `requires` has a circular dependency
 --> eip-1.md:3:10
  |
3 | requires: 2
  |          ^^ leads back to this proposal
  |
  = help: circular dependency: 1 -> 2 -> 1
"#
    );
}

#[tokio::test]
async fn three_node_cycle() {
    let reports = lint(
        &[
            (
                "eip-1.md",
                r#"---
eip: 1
requires: 2
---
hello world"#,
            ),
            (
                "eip-2.md",
                r#"---
eip: 2
requires: 3
---
hello world"#,
            ),
            (
                "eip-3.md",
                r#"---
eip: 3
requires: 1
---
hello world"#,
            ),
        ],
        "eip-1.md",
    )
    .await;

    assert_eq!(
        reports,
        r#"error[preamble-requires-cycle]: preamble header `requires` has a circular dependency
 --> eip-1.md:3:10
  |
3 | requires: 2
  |          ^^ leads back to this proposal
  |
  = help: circular dependency: 1 -> 2 -> 3 -> 1
"#
    );
}

#[tokio::test]
async fn self_cycle() {
    let reports = lint(
        &[(
            "eip-1.md",
            r#"---
eip: 1
requires: 1
---
hello world"#,
        )],
        "eip-1.md",
    )
    .await;

    assert_eq!(
        reports,
        r#"error[preamble-requires-cycle]: preamble header `requires` has a circular dependency
 --> eip-1.md:3:10
  |
3 | requires: 1
  |          ^^ leads back to this proposal
  |
  = help: circular dependency: 1 -> 1
"#
    );
}

#[tokio::test]
async fn unrelated_cycle_is_not_reported() {
    let reports = lint(
        &[
            (
                "eip-1.md",
                r#"---
eip: 1
requires: 2
---
hello world"#,
            ),
            (
                "eip-2.md",
                r#"---
eip: 2
requires: 3
---
hello world"#,
            ),
            (
                "eip-3.md",
                r#"---
eip: 3
requires: 2
---
hello world"#,
            ),
        ],
        "eip-1.md",
    )
    .await;

    assert_eq!(reports, "");
}

#[tokio::test]
async fn only_one_require_cycles() {
    let reports = lint(
        &[
            (
                "eip-1.md",
                r#"---
eip: 1
requires: 2, 3
---
hello world"#,
            ),
            (
                "eip-2.md",
                r#"---
eip: 2
requires: 1
---
hello world"#,
            ),
            (
                "eip-3.md",
                r#"---
eip: 3
---
hello world"#,
            ),
        ],
        "eip-1.md",
    )
    .await;

    assert_eq!(
        reports,
        r#"error[preamble-requires-cycle]: preamble header `requires` has a circular dependency
 --> eip-1.md:3:10
  |
3 | requires: 2, 3
  |          ^^ leads back to this proposal
  |
  = help: circular dependency: 1 -> 2 -> 1
"#
    );
}

#[tokio::test]
async fn missing_proposal() {
    let reports = lint(
        &[(
            "eip-1.md",
            r#"---
eip: 1
requires: 2
---
hello world"#,
        )],
        "eip-1.md",
    )
    .await;

    assert_eq!(reports, "");
}

#[tokio::test]
async fn missing_transitive_proposal() {
    let reports = lint(
        &[
            (
                "eip-1.md",
                r#"---
eip: 1
requires: 2
---
hello world"#,
            ),
            (
                "eip-2.md",
                r#"---
eip: 2
requires: 999
---
hello world"#,
            ),
        ],
        "eip-1.md",
    )
    .await;

    assert_eq!(reports, "");
}
