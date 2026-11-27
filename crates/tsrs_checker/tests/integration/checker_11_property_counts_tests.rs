use tsrs_ast::Symbol;
use tsrs_ast::SymbolFlags;
use tsrs_checker::checker_11::*;
use tsrs_core::alloc_slice;

#[test]
fn ordered_counts_reuse_without_leaking_nested_state() {
    let first = Symbol::new(SymbolFlags::Property, "first");
    let second = Symbol::new(SymbolFlags::Property | SymbolFlags::Optional, "second");
    let third = Symbol::new(SymbolFlags::Property, "third");
    let optional_first = Symbol::new(SymbolFlags::Property | SymbolFlags::Optional, "first");

    let mut outer = NameCounts::default();
    outer.lists.push(alloc_slice(&[second, optional_first]));
    outer.lists.push(alloc_slice(&[first, third, second]));
    outer.count_lists(5);
    assert_eq!(
        outer
            .entries
            .iter()
            .map(|&(name, _, count, may_reduce)| (name, count, may_reduce))
            .collect::<Vec<_>>(),
        [("second", 2, false), ("first", 2, true), ("third", 1, true)]
    );

    let mut inner = NameCounts::default();
    inner.lists.push(alloc_slice(&[third, first, third]));
    inner.count_lists(3);
    assert_eq!(
        inner
            .entries
            .iter()
            .map(|&(name, _, count, may_reduce)| (name, count, may_reduce))
            .collect::<Vec<_>>(),
        [("third", 2, true), ("first", 1, true)]
    );
    assert_eq!(
        outer
            .entries
            .iter()
            .map(|&(name, _, count, may_reduce)| (name, count, may_reduce))
            .collect::<Vec<_>>(),
        [("second", 2, false), ("first", 2, true), ("third", 1, true)]
    );

    let entries = outer.entries.as_ptr();
    let table = outer.table.as_ptr();
    outer.lists.clear();
    outer.lists.push(alloc_slice(&[optional_first, third]));
    outer.count_lists(2);
    assert_eq!(outer.entries.as_ptr(), entries);
    assert_eq!(outer.table.as_ptr(), table);
    assert_eq!(
        outer
            .entries
            .iter()
            .map(|&(name, _, count, may_reduce)| (name, count, may_reduce))
            .collect::<Vec<_>>(),
        [("first", 1, false), ("third", 1, true)]
    );
}
