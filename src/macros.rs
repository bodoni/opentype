// Implement writing via graphs for an enumeration whose variants hold a value each, which is
// written as it is, together with writing on its own via a graph.
macro_rules! variants {
    ($name:ident { $($variant:ident),* $(,)? }) => {
        impl crate::graph::Write for $name {
            fn write(&self, graph: &mut crate::graph::Graph, _: ()) -> crate::Result<()> {
                match self {
                    $(Self::$variant(value) => graph.put(value),)*
                }
            }
        }

        impl crate::value::Write for $name {
            #[inline]
            fn write<T: crate::tape::Write>(&self, tape: &mut T) -> crate::Result<()> {
                tape.give_bytes(&crate::graph::Write::to_bytes(self, ())?)
            }
        }
    };
}
