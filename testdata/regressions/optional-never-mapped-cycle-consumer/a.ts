type Base = { value?: string };
type A = { [K in keyof Base]: Both[K] };
type Both = A & { value?: number };
const value: Both = {};
