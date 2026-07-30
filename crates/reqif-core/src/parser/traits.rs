use crate::parser::source::LoadedSource;

pub trait Parser {
    fn parse(&self, source: LoadedSource) -> Result<crate::model::schema::ReqIfSchema, String>;
}
