// Shared by the exporter and the generated function. Keep the instruction
// stream flat so nested components do not hit the JSON parser's depth limit.
use serde_json::{Value as Token, json};
use zidren_runtime::{Expr, Op, Prop, Value};

type Tokens = std::vec::IntoIter<Token>;

trait Wire: Sized {
    fn write(&self, out: &mut Vec<Token>);
    fn read(input: &mut Tokens) -> Option<Self>;
}

macro_rules! scalars {
    ($($ty:ty),*) => {$(
        impl Wire for $ty {
            fn write(&self, out: &mut Vec<Token>) { out.push(json!(self)); }
            fn read(input: &mut Tokens) -> Option<Self> {
                serde_json::from_value(input.next()?).ok()
            }
        }
    )*};
}
scalars!(String, bool, u32, usize, i64);

// The runtime uses static references only for these compiler-defined names.
impl Wire for &'static str {
    fn write(&self, out: &mut Vec<Token>) {
        out.push(json!(self));
    }
    fn read(input: &mut Tokens) -> Option<Self> {
        const NAMES: &[&str] = &[
            "pending",
            "then",
            "catch",
            "trim",
            "to_lowercase",
            "to_uppercase",
            "is_empty",
            "contains",
            "len",
            "join",
            "split",
            "push",
            "remove",
            "reverse",
            "clear",
            "starts_with",
            "ends_with",
        ];
        let token = input.next()?;
        NAMES.iter().copied().find(|name| token == *name)
    }
}

impl<T: Wire> Wire for Vec<T> {
    fn write(&self, out: &mut Vec<Token>) {
        self.len().write(out);
        for item in self {
            item.write(out);
        }
    }
    fn read(input: &mut Tokens) -> Option<Self> {
        let n = usize::read(input)?;
        if n > input.len() {
            return None;
        }
        (0..n).map(|_| T::read(input)).collect()
    }
}
impl<T: Wire> Wire for Box<T> {
    fn write(&self, out: &mut Vec<Token>) {
        (**self).write(out);
    }
    fn read(input: &mut Tokens) -> Option<Self> {
        Some(Box::new(T::read(input)?))
    }
}
impl<T: Wire> Wire for Option<T> {
    fn write(&self, out: &mut Vec<Token>) {
        self.is_some().write(out);
        if let Some(item) = self {
            item.write(out);
        }
    }
    fn read(input: &mut Tokens) -> Option<Self> {
        Some(if bool::read(input)? {
            Some(T::read(input)?)
        } else {
            None
        })
    }
}
impl<A: Wire, B: Wire> Wire for (A, B) {
    fn write(&self, out: &mut Vec<Token>) {
        self.0.write(out);
        self.1.write(out);
    }
    fn read(input: &mut Tokens) -> Option<Self> {
        Some((A::read(input)?, B::read(input)?))
    }
}
impl<T: Wire> Wire for std::collections::BTreeMap<String, T> {
    fn write(&self, out: &mut Vec<Token>) {
        self.len().write(out);
        for (key, value) in self {
            key.write(out);
            value.write(out);
        }
    }
    fn read(input: &mut Tokens) -> Option<Self> {
        let entries = Vec::<(String, T)>::read(input)?;
        Some(entries.into_iter().collect())
    }
}

// One exhaustive definition for both directions. Adding a runtime operation
// requires declaring its fields here, including operations with named fields.
macro_rules! instructions {
    ($ty:ident { $($variant:ident $(($($arg:ident),*))? $({$($field:ident),*})?),* $(,)? }) => {
        impl Wire for $ty {
            fn write(&self, out: &mut Vec<Token>) {
                match self {
                    $(Self::$variant $(($($arg),*))? $({$($field),*})? => {
                        out.push(Token::from(stringify!($variant)));
                        $($($arg.write(out);)*)?
                        $($($field.write(out);)*)?
                    }),*
                }
            }
            fn read(input: &mut Tokens) -> Option<Self> {
                Some(match input.next()?.as_str()? {
                    $(stringify!($variant) => {
                        $($(let $arg = Wire::read(input)?;)*)?
                        Self::$variant $(($($arg),*))? $({$($field: Wire::read(input)?),*})?
                    }),*,
                    _ => return None,
                })
            }
        }
    };
}

instructions!(Value { Text(s), Num(n), Bool(b), List(items), Object(fields) });
instructions!(Expr {
    Await(source,branch), Invoke(name,args), Lit(value), Var(name), Param(name),
    Translate(key), Query(key,all), Field(base,key), Array(items), Classes(base,flags),
    TextMethod(name,receiver,arg), Bin(op,left,right), Not(expr), If(test,yes,no),
});
instructions!(Prop { Read(expr), Initial(expr), Bind(name) });
instructions!(Op {
    Shared(name,key,persist,initial), Resource(name,path,server,timeout), Http(name),
    Live(name,path,enabled), ReactiveResource(name,path,args,delay,cache), Poll(name,delay),
    Hook(name,args), Head(fields), Script(source,url,module), Html(text), Print(expr),
    Attr(name,expr), Let(name,expr), DefaultProp(name,expr), MutableProp(name,expr),
    CopyTarget(id), FocusGroup(name), State(name,expr), Event(name,args), Bind(name,key), Textarea(key),
    Select{key,multiple,body}, Selected(expr), Group{key,option,multiple},
    Slot(name,body), Boundary(body,fallback), If(expr,yes,no),
    Each{list,name,index,key,body,empty}, RowKey, Component(name,props,slots),
});

pub fn encode(ops: &[Op]) -> Vec<Token> {
    let mut tokens = Vec::new();
    ops.len().write(&mut tokens);
    for op in ops {
        op.write(&mut tokens);
    }
    tokens
}

pub fn decode(tokens: Vec<Token>) -> Option<Vec<Op>> {
    let mut input = tokens.into_iter();
    let ops = Vec::read(&mut input)?;
    input.next().is_none().then_some(ops)
}
