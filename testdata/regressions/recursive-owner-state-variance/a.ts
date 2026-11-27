type Keys = `p${0 | 1 | 2 | 3 | 4 | 5 | 6 | 7 | 8 | 9 | 10 | 11 | 12 | 13 | 14 | 15 | 16 | 17 | 18 | 19 | 20 | 21 | 22 | 23 | 24 | 25 | 26 | 27 | 28 | 29 | 30 | 31}`;
type Variant<I> = { [K in Keys]: I };
type Members = Variant<0> | Variant<1> | Variant<2> | Variant<3> | Variant<4> | Variant<5> | Variant<6> | Variant<7>;
type OwnerState<T> = Props<T> & Partial<Members>;
interface Props<T> { renderOption?: (ownerState: OwnerState<T>) => void; value: T }
declare const source: Props<false>;
const target: Props<true> = source;
