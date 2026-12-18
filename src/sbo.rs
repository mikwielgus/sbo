// SPDX-FileCopyrightText: 2026 sbo contributors
//
// SPDX-License-Identifier: MIT OR Apache-2.0

use core::ops::{Deref, DerefMut, Index, IndexMut};

#[derive(Clone, Copy)]
pub enum Sbo<L, S> {
    Small(S),
    Large(L),
}

impl<L, S: Default> Default for Sbo<L, S> {
    #[inline]
    fn default() -> Self {
        Sbo::Small(<S as Default>::default())
    }
}

impl<T, L: Deref<Target = T>, S: Deref<Target = T>> Deref for Sbo<L, S> {
    type Target = T;

    #[inline]
    fn deref(self: &Self) -> &Self::Target {
        match self {
            Sbo::Small(small) => small.deref(),
            Sbo::Large(large) => large.deref(),
        }
    }
}

impl<T, L: DerefMut<Target = T>, S: DerefMut<Target = T>> DerefMut for Sbo<L, S> {
    #[inline]
    fn deref_mut(self: &mut Self) -> &mut Self::Target {
        match self {
            Sbo::Small(small) => small.deref_mut(),
            Sbo::Large(large) => large.deref_mut(),
        }
    }
}

impl<I, O, L: Index<I, Output = O>, S: Index<I, Output = O>> Index<I> for Sbo<L, S> {
    type Output = O;

    fn index(&self, index: I) -> &Self::Output {
        match self {
            Sbo::Small(small) => small.index(index),
            Sbo::Large(large) => large.index(index),
        }
    }
}

impl<O, I, L: IndexMut<I, Output = O>, S: IndexMut<I, Output = O>> IndexMut<I> for Sbo<L, S> {
    fn index_mut(&mut self, index: I) -> &mut Self::Output {
        match self {
            Sbo::Small(small) => small.index_mut(index),
            Sbo::Large(large) => large.index_mut(index),
        }
    }
}
