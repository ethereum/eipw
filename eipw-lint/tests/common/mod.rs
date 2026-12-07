/*
 * This Source Code Form is subject to the terms of the Mozilla Public
 * License, v. 2.0. If a copy of the MPL was not distributed with this
 * file, You can obtain one at https://mozilla.org/MPL/2.0/.
 */

use std::future::Future;
use std::pin::pin;
use std::sync::Arc;
use std::task::{Context, Poll, Wake, Waker};

struct Noop;

impl Wake for Noop {
    fn wake(self: Arc<Self>) {}
}

pub trait ExpectReady: Future + Sized {
    #[track_caller]
    fn expect_ready(self) -> Self::Output {
        let waker = Waker::from(Arc::new(Noop));
        match pin!(self).poll(&mut Context::from_waker(&waker)) {
            Poll::Ready(output) => output,
            Poll::Pending => panic!("in-memory lint check was pending after one poll"),
        }
    }
}

impl<F: Future> ExpectReady for F {}
