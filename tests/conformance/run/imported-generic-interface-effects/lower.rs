// Generated deterministically by Terrane <version>.
include!("lower.support.rs");
// Source: contracts/api.trn
// Namespace: contracts
pub trait ParserProtocol<TerraneType45>: Send + Sync {
    fn clone_box(&self) -> Box<dyn ParserProtocol<TerraneType45>>;
    fn separate_box(&self) -> Box<dyn ParserProtocol<TerraneType45>>;
    fn parse_value(
        &self,
        source: String,
    ) -> Result<terrane_int_support::Int, TerraneError>;
}
impl<TerraneType45> Clone for Box<dyn ParserProtocol<TerraneType45>> {
    fn clone(&self) -> Self {
        ParserProtocol::clone_box(&**self)
    }
}
pub struct Parser<TerraneType45>(Box<dyn ParserProtocol<TerraneType45>>);
impl<TerraneType45> Clone for Parser<TerraneType45> {
    fn clone(&self) -> Self {
        Self(self.0.clone())
    }
}
impl<TerraneType45> Parser<TerraneType45> {
    pub fn parse_value(
        &self,
        source: String,
    ) -> Result<terrane_int_support::Int, TerraneError> {
        self.0.parse_value(source)
    }
}
pub trait PairedParserProtocol<TerraneType45, TerraneType46>: Send + Sync {
    fn clone_box(&self) -> Box<dyn PairedParserProtocol<TerraneType45, TerraneType46>>;
    fn separate_box(
        &self,
    ) -> Box<dyn PairedParserProtocol<TerraneType45, TerraneType46>>;
    fn parse_first(
        &self,
        source: String,
    ) -> Result<terrane_int_support::Int, TerraneError>;
    fn parse_second(&self) -> Result<terrane_int_support::Int, TerraneError>;
}
impl<TerraneType45, TerraneType46> Clone
for Box<dyn PairedParserProtocol<TerraneType45, TerraneType46>> {
    fn clone(&self) -> Self {
        PairedParserProtocol::clone_box(&**self)
    }
}
pub struct PairedParser<TerraneType45, TerraneType46>(
    Box<dyn PairedParserProtocol<TerraneType45, TerraneType46>>,
);
impl<TerraneType45, TerraneType46> Clone for PairedParser<TerraneType45, TerraneType46> {
    fn clone(&self) -> Self {
        Self(self.0.clone())
    }
}
impl<TerraneType45, TerraneType46> PairedParser<TerraneType45, TerraneType46> {
    pub fn parse_first(
        &self,
        source: String,
    ) -> Result<terrane_int_support::Int, TerraneError> {
        self.0.parse_first(source)
    }
    pub fn parse_second(&self) -> Result<terrane_int_support::Int, TerraneError> {
        self.0.parse_second()
    }
}
// Source: src/main.trn
// Namespace: app
#[derive(Clone)]
pub struct Hexadecimal {}
impl Hexadecimal {
    pub fn terrane_construct() -> Self {
        Self {}
    }
    pub fn parse_value(
        &self,
        source: String,
    ) -> Result<terrane_int_support::Int, TerraneError> {
        return Ok(
            __terrane_raised_err(
                terrane_int_support::parse_radix(&source, &16),
                0 /* terrane-site: src/main.trn:7:17-7:33 */,
            )?,
        );
    }
}
impl ParserProtocol<crate::__terrane_builtin_errors::CoercionError> for Hexadecimal {
    fn clone_box(
        &self,
    ) -> Box<dyn ParserProtocol<crate::__terrane_builtin_errors::CoercionError>> {
        Box::new(self.clone())
    }
    fn separate_box(
        &self,
    ) -> Box<dyn ParserProtocol<crate::__terrane_builtin_errors::CoercionError>> {
        Box::new(self.clone())
    }
    fn parse_value(
        &self,
        source: String,
    ) -> Result<terrane_int_support::Int, TerraneError> {
        Hexadecimal::parse_value(&*self, source)
    }
}
impl From<Hexadecimal> for Parser<crate::__terrane_builtin_errors::CoercionError> {
    fn from(value: Hexadecimal) -> Self {
        Self(Box::new(value))
    }
}
#[derive(Clone)]
pub struct SplitParser {}
impl SplitParser {
    pub fn terrane_construct() -> Self {
        Self {}
    }
    pub fn parse_first(
        &self,
        source: String,
    ) -> Result<terrane_int_support::Int, TerraneError> {
        return Ok(
            __terrane_raised_err(
                terrane_int_support::parse_radix(&source, &16),
                1 /* terrane-site: src/main.trn:11:17-11:33 */,
            )?,
        );
    }
    pub fn parse_second(&self) -> Result<terrane_int_support::Int, TerraneError> {
        return Err(
            TerraneError::raised(
                TerraneErrorKind::DivisionByZero,
                2 /* terrane-site: src/main.trn:13:9-13:31 */,
            ),
        );
    }
}
impl PairedParserProtocol<
    crate::__terrane_builtin_errors::CoercionError,
    crate::__terrane_builtin_errors::DivisionByZero,
> for SplitParser {
    fn clone_box(
        &self,
    ) -> Box<
        dyn PairedParserProtocol<
            crate::__terrane_builtin_errors::CoercionError,
            crate::__terrane_builtin_errors::DivisionByZero,
        >,
    > {
        Box::new(self.clone())
    }
    fn separate_box(
        &self,
    ) -> Box<
        dyn PairedParserProtocol<
            crate::__terrane_builtin_errors::CoercionError,
            crate::__terrane_builtin_errors::DivisionByZero,
        >,
    > {
        Box::new(self.clone())
    }
    fn parse_first(
        &self,
        source: String,
    ) -> Result<terrane_int_support::Int, TerraneError> {
        SplitParser::parse_first(&*self, source)
    }
    fn parse_second(&self) -> Result<terrane_int_support::Int, TerraneError> {
        SplitParser::parse_second(&*self)
    }
}
impl From<SplitParser>
for PairedParser<
    crate::__terrane_builtin_errors::CoercionError,
    crate::__terrane_builtin_errors::DivisionByZero,
> {
    fn from(value: SplitParser) -> Self {
        Self(Box::new(value))
    }
}
fn main() {
    let concrete: Hexadecimal;
    let single: Parser<crate::__terrane_builtin_errors::CoercionError>;
    let split: PairedParser<
        crate::__terrane_builtin_errors::CoercionError,
        crate::__terrane_builtin_errors::DivisionByZero,
    >;
    concrete = Hexadecimal::terrane_construct();
    println!(
        "{}", terrane_scalar_support::scalar_text(&{ let __terrane_shared_argument_0 =
        String::from("a"); __terrane_traced(concrete
        .parse_value(__terrane_shared_argument_0), 3 /* terrane-site: src/main.trn:17:13-17:38 */) })
    );
    single = <Parser<
        crate::__terrane_builtin_errors::CoercionError,
    >>::from(Hexadecimal::terrane_construct());
    let __terrane_completion_0: TerraneCompletion<()> = (|| {
        let __terrane_try_0: TerraneCompletion<()> = (|| {
            println!(
                "{}", terrane_scalar_support::scalar_text(&{ let
                __terrane_shared_argument_0 = String::from("not hex");
                __terrane_traced_completion!(single
                .parse_value(__terrane_shared_argument_0), 4 /* terrane-site: src/main.trn:20:17-20:46 */) })
            );
            TerraneCompletion::Normal
        })();
        match __terrane_try_0 {
            TerraneCompletion::Return(value) => return TerraneCompletion::Return(value),
            TerraneCompletion::Break => return TerraneCompletion::Break,
            TerraneCompletion::Continue => return TerraneCompletion::Continue,
            TerraneCompletion::Normal => {}
            TerraneCompletion::Error(__terrane_error_0) => {
                let mut __terrane_handled_0 = false;
                if !__terrane_handled_0
                    && __terrane_error_0.kind == TerraneErrorKind::CoercionError
                {
                    __terrane_handled_0 = true;
                    println!("{}", String::from("caught single"));
                }
                if !__terrane_handled_0 {
                    return TerraneCompletion::Error(__terrane_error_0);
                }
            }
        }
        TerraneCompletion::Normal
    })();
    match __terrane_completion_0 {
        TerraneCompletion::Normal => {}
        TerraneCompletion::Return(value) => return value,
        TerraneCompletion::Error(error) => __terrane_uncaught(error),
        TerraneCompletion::Break | TerraneCompletion::Continue => {
            __terrane_generated_defect("loop control escaped a non-loop try")
        }
    }
    split = <PairedParser<
        crate::__terrane_builtin_errors::CoercionError,
        crate::__terrane_builtin_errors::DivisionByZero,
    >>::from(SplitParser::terrane_construct());
    println!(
        "{}", terrane_scalar_support::scalar_text(&{ let __terrane_shared_argument_0 =
        String::from("b"); __terrane_traced(split
        .parse_first(__terrane_shared_argument_0), 5 /* terrane-site: src/main.trn:25:13-25:35 */) })
    );
    let __terrane_completion_1: TerraneCompletion<()> = (|| {
        let __terrane_try_1: TerraneCompletion<()> = (|| {
            println!(
                "{}", terrane_scalar_support::scalar_text(&{ let
                __terrane_shared_argument_0 = String::from("not hex");
                __terrane_traced_completion!(split
                .parse_first(__terrane_shared_argument_0), 6 /* terrane-site: src/main.trn:27:17-27:45 */) })
            );
            TerraneCompletion::Normal
        })();
        match __terrane_try_1 {
            TerraneCompletion::Return(value) => return TerraneCompletion::Return(value),
            TerraneCompletion::Break => return TerraneCompletion::Break,
            TerraneCompletion::Continue => return TerraneCompletion::Continue,
            TerraneCompletion::Normal => {}
            TerraneCompletion::Error(__terrane_error_1) => {
                let mut __terrane_handled_1 = false;
                if !__terrane_handled_1
                    && __terrane_error_1.kind == TerraneErrorKind::CoercionError
                {
                    __terrane_handled_1 = true;
                    println!("{}", String::from("caught first"));
                }
                if !__terrane_handled_1 {
                    return TerraneCompletion::Error(__terrane_error_1);
                }
            }
        }
        TerraneCompletion::Normal
    })();
    match __terrane_completion_1 {
        TerraneCompletion::Normal => {}
        TerraneCompletion::Return(value) => return value,
        TerraneCompletion::Error(error) => __terrane_uncaught(error),
        TerraneCompletion::Break | TerraneCompletion::Continue => {
            __terrane_generated_defect("loop control escaped a non-loop try")
        }
    }
    let __terrane_completion_2: TerraneCompletion<()> = (|| {
        let __terrane_try_2: TerraneCompletion<()> = (|| {
            println!(
                "{}",
                terrane_scalar_support::scalar_text(&__terrane_traced_completion!(split
                .parse_second(), 7 /* terrane-site: src/main.trn:31:17-31:36 */))
            );
            TerraneCompletion::Normal
        })();
        match __terrane_try_2 {
            TerraneCompletion::Return(value) => return TerraneCompletion::Return(value),
            TerraneCompletion::Break => return TerraneCompletion::Break,
            TerraneCompletion::Continue => return TerraneCompletion::Continue,
            TerraneCompletion::Normal => {}
            TerraneCompletion::Error(__terrane_error_2) => {
                let mut __terrane_handled_2 = false;
                if !__terrane_handled_2
                    && __terrane_error_2.kind == TerraneErrorKind::DivisionByZero
                {
                    __terrane_handled_2 = true;
                    println!("{}", String::from("caught second"));
                }
                if !__terrane_handled_2 {
                    return TerraneCompletion::Error(__terrane_error_2);
                }
            }
        }
        TerraneCompletion::Normal
    })();
    match __terrane_completion_2 {
        TerraneCompletion::Normal => {}
        TerraneCompletion::Return(value) => return value,
        TerraneCompletion::Error(error) => __terrane_uncaught(error),
        TerraneCompletion::Break | TerraneCompletion::Continue => {
            __terrane_generated_defect("loop control escaped a non-loop try")
        }
    }
}
