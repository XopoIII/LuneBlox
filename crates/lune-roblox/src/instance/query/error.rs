use thiserror::Error;

/**
    An error produced while parsing or evaluating a `QueryDescendants` selector.

    The messages for the confirmed cases (`PropertyExpectedEquals`,
    `ExpectedPropertyValue`, `ExpectedCloseBracket`, and the unsupported-type
    errors) are matched to the exact strings produced by the live Roblox engine.
*/
#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub enum QueryError {
    /// The property filter is missing `=` after the property name.
    #[error("'=' expected after property name")]
    PropertyExpectedEquals,
    /// The property filter has no identifier for its value.
    #[error("Expected identifier for a property value")]
    ExpectedPropertyValue,
    /// A property filter was not closed with `]`.
    #[error("Expected ']' to complete a property filter")]
    ExpectedCloseBracket,
    /// The selector is empty or starts with an unknown character.
    #[error("Expected a tag, class, name, or attribute selector")]
    ExpectedSelector,
    /// An identifier was expected.
    #[error("Expected an identifier")]
    ExpectedIdentifier,
    /// There are trailing characters after a complete selector.
    #[error("Unexpected trailing character in selector")]
    UnexpectedToken,
    /// A pseudo-class was not closed with `)`.
    #[error("Expected ')' to complete a pseudo-class selector")]
    ExpectedCloseParen,
    /// The pseudo-class is not `:not` or `:has`.
    #[error("Unsupported pseudo-class ':{0}' (only ':not' and ':has' are supported)")]
    UnknownPseudoClass(String),
    /// A pseudo-class is missing its `(`.
    #[error("Expected '(' after pseudo-class ':{0}'")]
    PseudoExpectedParen(String),
    /// A quoted value was not closed.
    #[error("Expected '\"' to complete a quoted value")]
    UnterminatedString,
    /// The property's type cannot be compared in a query.
    #[error("Property {name} of type {ty} is not supported for comparison")]
    UnsupportedPropertyType {
        /// The property name.
        name: String,
        /// The property type.
        ty: String,
    },
    /// The attribute's type cannot be compared in a query.
    #[error("Attribute {name} of type {ty} is not supported for comparison")]
    UnsupportedAttributeType {
        /// The attribute name.
        name: String,
        /// The attribute type.
        ty: String,
    },
}

/**
    Result type alias for any result returning `QueryError` in its error branch.
*/
pub type QueryResult<T> = Result<T, QueryError>;
