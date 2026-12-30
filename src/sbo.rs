// SPDX-FileCopyrightText: 2026 sbo contributors
//
// SPDX-License-Identifier: MIT OR Apache-2.0

use core::iter::{DoubleEndedIterator, ExactSizeIterator, FusedIterator};
use core::ops::{Deref, DerefMut, Index, IndexMut};

use maplike::abc::{Container, Keyed};
use maplike::ctors::{WithCapacity, WithOne};
use maplike::iter::{IntoIter, IntoValues, Iter, Values};
use maplike::ops::{Capacity, ContainsKey, Get, Len, Modify, Push, Put, Set, SetOrExpandTo};

#[derive(Clone, Copy)]
pub enum Sbo<L, S> {
    Small(S),
    Large(L),
}

impl<L, S> Sbo<L, S> {
    #[inline]
    pub fn is_small(&self) -> bool {
        matches!(self, Sbo::Small(..))
    }

    #[inline]
    pub fn is_large(&self) -> bool {
        matches!(self, Sbo::Large(..))
    }
}

impl<L, S: Capacity + Len> Sbo<L, S> {
    #[inline]
    pub fn is_small_and_full(&self) -> bool {
        match self {
            Sbo::Small(small) => Len::len(small) >= small.capacity(),
            Sbo::Large(_) => false,
        }
    }
}

impl<L, S: Default> Sbo<L, S> {
    pub fn new() -> Self {
        Self::default()
    }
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

    #[inline]
    fn index(&self, index: I) -> &Self::Output {
        match self {
            Sbo::Small(small) => small.index(index),
            Sbo::Large(large) => large.index(index),
        }
    }
}

impl<O, I, L: IndexMut<I, Output = O>, S: IndexMut<I, Output = O>> IndexMut<I> for Sbo<L, S> {
    #[inline]
    fn index_mut(&mut self, index: I) -> &mut Self::Output {
        match self {
            Sbo::Small(small) => small.index_mut(index),
            Sbo::Large(large) => large.index_mut(index),
        }
    }
}

impl<L, S: Container> Container for Sbo<L, S> {
    type Value = S::Value;
}

impl<L, S: Keyed> Keyed for Sbo<L, S> {
    type Key = S::Key;
}

impl<L, S: WithCapacity> WithCapacity for Sbo<L, S> {
    #[inline]
    fn with_capacity(capacity: usize) -> Self {
        Self::with_capacity(capacity)
    }
}

impl<L, S: WithCapacity> Sbo<L, S> {
    #[inline]
    pub fn with_capacity(capacity: usize) -> Self {
        Self::Small(WithCapacity::with_capacity(capacity))
    }
}

impl<L, S: Container + WithOne<S::Value>> WithOne<S::Value> for Sbo<L, S> {
    #[inline]
    fn with_one(value: S::Value) -> Self {
        Self::with_one(value)
    }
}

impl<L, S: Container + WithOne<S::Value>> Sbo<L, S> {
    #[inline]
    pub fn with_one(value: S::Value) -> Self {
        Self::Small(WithOne::with_one(value))
    }
}

impl<K, L: ContainsKey<K>, S: ContainsKey<K>> ContainsKey<K> for Sbo<L, S> {
    #[inline]
    fn contains_key(&self, key: &K) -> bool {
        self.contains_key(key)
    }
}

impl<L, S> Sbo<L, S> {
    #[inline]
    pub fn contains_key<K>(&self, key: &K) -> bool
    where
        L: ContainsKey<K>,
        S: ContainsKey<K>,
    {
        match self {
            Sbo::Small(small) => small.contains_key(key),
            Sbo::Large(large) => large.contains_key(key),
        }
    }
}

impl<K: ?Sized, L: Get<K> + Container<Value = S::Value>, S: Get<K>> Get<K> for Sbo<L, S> {
    #[inline]
    fn get(&self, key: &K) -> Option<&Self::Value> {
        self.get(key)
    }
}

impl<L, S> Sbo<L, S> {
    #[inline]
    pub fn get<K: ?Sized>(&self, key: &K) -> Option<&S::Value>
    where
        L: Get<K> + Container<Value = S::Value>,
        S: Get<K>,
    {
        match self {
            Sbo::Small(small) => Get::get(small, key),
            Sbo::Large(large) => Get::get(large, key),
        }
    }
}

impl<K, L: Set<K, Output = <S as Set<K>>::Output> + Container<Value = S::Value>, S: Set<K>> Set<K>
    for Sbo<L, S>
{
    type Output = <S as Set<K>>::Output;

    #[inline]
    fn set(&mut self, key: K, value: Self::Value) -> Self::Output {
        self.set(key, value)
    }
}

impl<L, S> Sbo<L, S> {
    #[inline]
    pub fn set<K>(&mut self, key: K, value: S::Value) -> <S as Set<K>>::Output
    where
        L: Set<K, Output = <S as Set<K>>::Output> + Container<Value = S::Value>,
        S: Set<K>,
    {
        match self {
            Sbo::Small(small) => Set::set(small, key, value),
            Sbo::Large(large) => Set::set(large, key, value),
        }
    }
}

impl<
    K,
    L: SetOrExpandTo<K, Output = <S as SetOrExpandTo<K>>::Output> + Container<Value = S::Value>,
    S: SetOrExpandTo<K>,
> SetOrExpandTo<K> for Sbo<L, S>
{
    type Output = <S as SetOrExpandTo<K>>::Output;

    #[inline]
    fn set_or_expand_to(&mut self, key: K, value: Self::Value) -> Self::Output {
        self.set_or_expand_to(key, value)
    }
}

impl<L, S> Sbo<L, S> {
    #[inline]
    pub fn set_or_expand_to<K>(
        &mut self,
        key: K,
        value: S::Value,
    ) -> <S as SetOrExpandTo<K>>::Output
    where
        L: SetOrExpandTo<K, Output = <S as SetOrExpandTo<K>>::Output> + Container<Value = S::Value>,
        S: SetOrExpandTo<K>,
    {
        match self {
            Sbo::Small(small) => SetOrExpandTo::set_or_expand_to(small, key, value),
            Sbo::Large(large) => SetOrExpandTo::set_or_expand_to(large, key, value),
        }
    }
}

impl<K: ?Sized, L: Modify<K> + Container<Value = S::Value>, S: Modify<K>> Modify<K> for Sbo<L, S> {
    #[inline]
    fn modify<F: FnMut(&mut Self::Value)>(&mut self, key: &K, f: F) {
        self.modify(key, f)
    }
}

impl<L, S> Sbo<L, S> {
    #[inline]
    pub fn modify<K: ?Sized, F>(&mut self, key: &K, f: F)
    where
        L: Modify<K> + Container<Value = S::Value>,
        S: Modify<K>,
        F: FnMut(&mut S::Value),
    {
        match self {
            Sbo::Small(small) => Modify::modify(small, key, f),
            Sbo::Large(large) => Modify::modify(large, key, f),
        }
    }
}

impl<L: Default + Put<S::Value> + Container<Value = S::Value>, S: IntoValues> Sbo<L, S> {
    fn spill(&mut self) {
        let small = match core::mem::replace(self, Sbo::Large(L::default())) {
            Sbo::Small(small) => small,
            Sbo::Large(large) => {
                // Unreachable but still fail-safe.
                *self = Sbo::Large(large);
                return;
            }
        };

        let Sbo::Large(large) = self else {
            // Unreachable but still fail-safe.
            *self = Sbo::Small(small);
            return;
        };

        for value in IntoValues::into_values(small) {
            Put::put(large, value);
        }
    }
}

impl<
    L: Default + Push<Output = <S as Push>::Output> + Put<S::Value> + Container<Value = S::Value>,
    S: Push + Capacity + Len + IntoValues,
> Push for Sbo<L, S>
{
    type Output = <S as Push>::Output;

    #[inline]
    fn push(&mut self, value: Self::Value) -> Self::Output {
        self.push(value)
    }
}

impl<
    L: Default + Push<Output = <S as Push>::Output> + Put<S::Value> + Container<Value = S::Value>,
    S: Push + Capacity + Len + IntoValues,
> Sbo<L, S>
{
    #[inline]
    pub fn push(&mut self, value: S::Value) -> <S as Push>::Output {
        if self.is_small_and_full() {
            self.spill();
        }

        match self {
            Sbo::Small(small) => Push::push(small, value),
            Sbo::Large(large) => Push::push(large, value),
        }
    }
}

impl<
    E,
    L: Put<E> + Default + Put<S::Value> + Container<Value = S::Value>,
    S: Put<E> + Capacity + IntoValues + Len,
> Put<E> for Sbo<L, S>
{
    #[inline]
    fn put(&mut self, element: E) -> Option<E> {
        self.put(element)
    }
}

impl<L: Default + Put<S::Value> + Container<Value = S::Value>, S: Capacity + IntoValues + Len>
    Sbo<L, S>
{
    #[inline]
    pub fn put<E>(&mut self, element: E) -> Option<E>
    where
        L: Put<E>,
        S: Put<E>,
    {
        if self.is_small_and_full() {
            self.spill();
        }

        match self {
            Sbo::Small(small) => Put::put(small, element),
            Sbo::Large(large) => Put::put(large, element),
        }
    }
}

impl<L: Len, S: Len> Len for Sbo<L, S> {
    #[inline]
    fn len(&self) -> usize {
        self.len()
    }
}

impl<L: Len, S: Len> Sbo<L, S> {
    #[inline]
    pub fn len(&self) -> usize {
        match self {
            Sbo::Small(small) => Len::len(small),
            Sbo::Large(large) => Len::len(large),
        }
    }
}

#[derive(Clone)]
pub enum SboIter<L, S> {
    Small(S),
    Large(L),
}

impl<L: Iterator, S: Iterator<Item = L::Item>> Iterator for SboIter<L, S> {
    type Item = L::Item;

    #[inline]
    fn next(&mut self) -> Option<Self::Item> {
        match self {
            SboIter::Small(small) => small.next(),
            SboIter::Large(large) => large.next(),
        }
    }

    #[inline]
    fn size_hint(&self) -> (usize, Option<usize>) {
        match self {
            SboIter::Small(small) => small.size_hint(),
            SboIter::Large(large) => large.size_hint(),
        }
    }
}

impl<L: DoubleEndedIterator, S: DoubleEndedIterator<Item = L::Item>> DoubleEndedIterator
    for SboIter<L, S>
{
    #[inline]
    fn next_back(&mut self) -> Option<Self::Item> {
        match self {
            SboIter::Small(small) => small.next_back(),
            SboIter::Large(large) => large.next_back(),
        }
    }
}

impl<L: ExactSizeIterator, S: ExactSizeIterator<Item = L::Item>> ExactSizeIterator
    for SboIter<L, S>
{
    #[inline]
    fn len(&self) -> usize {
        match self {
            SboIter::Small(small) => small.len(),
            SboIter::Large(large) => large.len(),
        }
    }
}

impl<L: FusedIterator, S: FusedIterator<Item = L::Item>> FusedIterator for SboIter<L, S> {}

impl<'a, L: Values<'a> + Container<Value = S::Value>, S: Values<'a>> Values<'a> for Sbo<L, S> {
    type Values = SboIter<<L as Values<'a>>::Values, <S as Values<'a>>::Values>;

    #[inline]
    fn values(&'a self) -> Self::Values {
        self.values()
    }
}

impl<L, S> Sbo<L, S> {
    #[inline]
    pub fn values<'a>(&'a self) -> SboIter<<L as Values<'a>>::Values, <S as Values<'a>>::Values>
    where
        L: Values<'a> + Container<Value = S::Value>,
        S: Values<'a>,
    {
        match self {
            Sbo::Small(small) => SboIter::Small(Values::values(small)),
            Sbo::Large(large) => SboIter::Large(Values::values(large)),
        }
    }
}

impl<L: IntoValues + Container<Value = S::Value>, S: IntoValues> IntoValues for Sbo<L, S> {
    type IntoValues = SboIter<<L as IntoValues>::IntoValues, <S as IntoValues>::IntoValues>;

    #[inline]
    fn into_values(self) -> Self::IntoValues {
        self.into_values()
    }
}

impl<L, S> Sbo<L, S> {
    #[inline]
    pub fn into_values(
        self,
    ) -> SboIter<<L as IntoValues>::IntoValues, <S as IntoValues>::IntoValues>
    where
        L: IntoValues + Container<Value = S::Value>,
        S: IntoValues,
    {
        match self {
            Sbo::Small(small) => SboIter::Small(IntoValues::into_values(small)),
            Sbo::Large(large) => SboIter::Large(IntoValues::into_values(large)),
        }
    }
}

impl<'a, K, L: Iter<'a, K> + Container<Value = S::Value>, S: Iter<'a, K>> Iter<'a, K>
    for Sbo<L, S>
{
    type Iter = SboIter<<L as Iter<'a, K>>::Iter, <S as Iter<'a, K>>::Iter>;

    #[inline]
    fn iter(&'a self) -> Self::Iter {
        self.iter()
    }
}

impl<L, S> Sbo<L, S> {
    #[inline]
    pub fn iter<'a, K>(&'a self) -> SboIter<<L as Iter<'a, K>>::Iter, <S as Iter<'a, K>>::Iter>
    where
        L: Iter<'a, K> + Container<Value = S::Value>,
        S: Iter<'a, K>,
    {
        match self {
            Sbo::Small(small) => SboIter::Small(Iter::iter(small)),
            Sbo::Large(large) => SboIter::Large(Iter::iter(large)),
        }
    }
}

impl<K, L: IntoIter<K> + Container<Value = S::Value>, S: IntoIter<K>> IntoIter<K> for Sbo<L, S> {
    type IntoIter = SboIter<<L as IntoIter<K>>::IntoIter, <S as IntoIter<K>>::IntoIter>;

    #[inline]
    fn into_iter(self) -> Self::IntoIter {
        self.into_iter()
    }
}

impl<L, S> Sbo<L, S> {
    #[inline]
    pub fn into_iter<K>(self) -> SboIter<<L as IntoIter<K>>::IntoIter, <S as IntoIter<K>>::IntoIter>
    where
        L: IntoIter<K> + Container<Value = S::Value>,
        S: IntoIter<K>,
    {
        match self {
            Sbo::Small(small) => SboIter::Small(IntoIter::into_iter(small)),
            Sbo::Large(large) => SboIter::Large(IntoIter::into_iter(large)),
        }
    }
}

#[cfg(test)]
mod tests {
    use alloc::vec::Vec;
    use arrayvec::ArrayVec;

    use super::*;

    #[test]
    fn push_spills() {
        let mut sbovec: Sbo<Vec<i32>, ArrayVec<i32, 4>> = Sbo::new();

        assert_eq!(sbovec.push(0), 0);
        assert_eq!(sbovec.push(10), 1);
        assert_eq!(sbovec.push(20), 2);
        assert_eq!(sbovec.push(30), 3);

        assert!(sbovec.is_small_and_full());

        assert_eq!(sbovec.push(40), 4);
        assert!(sbovec.is_large());

        assert_eq!(sbovec.get(&0), Some(&0));
        assert_eq!(sbovec.get(&1), Some(&10));
        assert_eq!(sbovec.get(&2), Some(&20));
        assert_eq!(sbovec.get(&3), Some(&30));
        assert_eq!(sbovec.get(&4), Some(&40));
    }

    #[test]
    fn put_spills() {
        let mut sbovec: Sbo<Vec<i32>, ArrayVec<i32, 4>> = Sbo::new();

        assert_eq!(sbovec.put(0), None);
        assert_eq!(sbovec.put(10), None);
        assert_eq!(sbovec.put(20), None);
        assert_eq!(sbovec.put(30), None);

        assert!(sbovec.is_small_and_full());

        assert_eq!(sbovec.put(40), None);
        assert!(sbovec.is_large());

        assert_eq!(sbovec.get(&0), Some(&0));
        assert_eq!(sbovec.get(&1), Some(&10));
        assert_eq!(sbovec.get(&2), Some(&20));
        assert_eq!(sbovec.get(&3), Some(&30));
        assert_eq!(sbovec.get(&4), Some(&40));
    }

    // TODO: more tests.
}
