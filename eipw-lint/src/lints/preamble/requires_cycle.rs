/*
 * This Source Code Form is subject to the terms of the Mozilla Public
 * License, v. 2.0. If a copy of the MPL was not distributed with this
 * file, You can obtain one at https://mozilla.org/MPL/2.0/.
 */

use eipw_snippets::{Level, Snippet};

use crate::lints::{Context, Error, FetchContext, Lint};
use crate::{LevelExt, SnippetExt};

use serde::{Deserialize, Serialize};

use std::collections::HashSet;
use std::fmt::{Debug, Display};

#[derive(Debug, Clone, Serialize, Deserialize)]
#[cfg_attr(feature = "schema-version", derive(schemars::JsonSchema))]
pub struct RequiresCycle<S> {
    pub requires: S,
}

impl<S> RequiresCycle<S>
where
    S: AsRef<str>,
{
    fn find_cycle(&self, ctx: &Context<'_, '_>, from: u32, own: u32) -> Option<Vec<u32>> {
        let mut stack = vec![vec![from]];
        let mut visited = HashSet::new();

        while let Some(path) = stack.pop() {
            let current = *path.last().expect("paths are never empty");

            if current == own {
                return Some(path);
            }

            if !visited.insert(current) {
                continue;
            }

            let eip = match ctx.proposal(current) {
                Ok(eip) => eip,
                Err(_) => continue,
            };

            let field = match eip.preamble().by_name(self.requires.as_ref()) {
                Some(field) => field,
                None => continue,
            };

            for next in parse_requires(field.value()) {
                let mut path = path.clone();
                path.push(next);
                stack.push(path);
            }
        }

        None
    }
}

fn parse_requires(value: &str) -> Vec<u32> {
    value
        .split(',')
        .map(str::trim)
        .filter_map(|v| v.parse::<u32>().ok())
        .collect()
}

impl<S> Lint for RequiresCycle<S>
where
    S: Display + Debug + AsRef<str>,
{
    fn find_resources(&self, ctx: &FetchContext<'_>) -> Result<(), Error> {
        let field = match ctx.preamble().by_name(self.requires.as_ref()) {
            None => return Ok(()),
            Some(s) => s,
        };

        for proposal in parse_requires(field.value()) {
            ctx.fetch_proposal(proposal);
        }

        Ok(())
    }

    fn find_resources_transitively(&self) -> bool {
        true
    }

    fn lint<'a>(&self, slug: &'a str, ctx: &Context<'a, '_>) -> Result<(), Error> {
        let field = match ctx.preamble().by_name(self.requires.as_ref()) {
            None => return Ok(()),
            Some(s) => s,
        };

        let own = ctx
            .preamble()
            .by_name("eip")
            .map(|field| field.value().trim())
            .and_then(|value| value.parse::<u32>().ok());

        let own = match own {
            Some(own) => own,
            None => return Ok(()),
        };

        let name_count = field.name().len();
        let mut offset = 0;

        for item in field.value().split(',') {
            let item_count = item.len();
            let current = offset;
            offset += item_count + 1;

            let key = match item.trim().parse::<u32>() {
                Ok(key) => key,
                _ => continue,
            };

            let cycle = match self.find_cycle(ctx, key, own) {
                Some(cycle) => cycle,
                None => continue,
            };

            let chain = std::iter::once(own)
                .chain(cycle.iter().copied())
                .map(|number| number.to_string())
                .collect::<Vec<_>>()
                .join(" -> ");

            let label = format!(
                "preamble header `{}` has a circular dependency",
                self.requires
            );

            ctx.report(
                ctx.annotation_level()
                    .title(&label)
                    .id(slug)
                    .snippet(
                        Snippet::source(field.source())
                            .fold(false)
                            .line_start(field.line_start())
                            .origin_opt(ctx.origin())
                            .annotation(
                                ctx.annotation_level()
                                    .span_utf8(field.source(), name_count + current + 1, item_count)
                                    .label("leads back to this proposal"),
                            ),
                    )
                    .footer(Level::Help.title(&format!("circular dependency: {}", chain))),
            )?;
        }

        Ok(())
    }
}
