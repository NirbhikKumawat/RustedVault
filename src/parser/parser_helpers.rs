use crate::comparator::Comparator;
use crate::condition::Condition;
use crate::errors::VaultError;
use crate::errors::parsing::ParsingError;
use crate::parser::token::{Keyword, Token};
use crate::parser::{Parser, SpannedToken};
use crate::table::{Cell, CellType, Column, NamedCell, ValueType};

impl Parser {
    pub(super) fn parse_where(&mut self) -> Result<Vec<NamedCell>, VaultError> {
        self.advance();
        let list = self.expect_comma_lists(Self::expect_equal)?;
        Ok(list)
    }
    pub(super) fn parse_where_select(&mut self) -> Result<Vec<Condition>, VaultError> {
        self.advance();
        let list = self.parse_condition()?;
        Ok(vec![list])
    }
    fn parse_condition(&mut self) -> Result<Condition, VaultError> {
        let column = self.expect_identifier()?;
        let cmp = match self.current() {
            Some(SpannedToken {
                kind: Token::Compare(cmp),
                ..
            }) => cmp.clone(),
            _ => return Err(VaultError::ParsingError(ParsingError::ExpectedComparator)),
        };
        self.advance();
        let value = self.expect_value()?;
        Ok(Condition { column, cmp, value })
    }
    pub(super) fn expect_lparen(&mut self) -> Result<(), VaultError> {
        match self.current() {
            Some(SpannedToken {
                kind: Token::LParen,
                ..
            }) => {
                self.advance();
                Ok(())
            }
            _ => Err(VaultError::ParsingError(ParsingError::ExpectedToken {
                tok: "(".to_string(),
            })),
        }
    }
    pub(super) fn expect_rparen(&mut self) -> Result<(), VaultError> {
        match self.current() {
            Some(SpannedToken {
                kind: Token::RParen,
                ..
            }) => {
                self.advance();
                Ok(())
            }
            _ => Err(VaultError::ParsingError(ParsingError::ExpectedToken {
                tok: ")".to_string(),
            })),
        }
    }
    pub(super) fn expect_insert_cols(&mut self) -> Result<(Vec<String>, Vec<Column>), VaultError> {
        let mut primary_key = false;
        let mut pkeys = Vec::new();
        let mut expect_comma = false;
        let mut cols = Vec::new();
        loop {
            if expect_comma {
                if let Some(SpannedToken {
                    kind: Token::Comma, ..
                }) = self.current()
                {
                    self.advance();
                } else {
                    break;
                }
            }
            if let Some(SpannedToken {
                kind: Token::Keyword(Keyword::PRIMARY),
                ..
            }) = self.current()
            {
                if primary_key {
                    return Err(VaultError::ParsingError(
                        ParsingError::MultiplePrimaryKeyDefinitions,
                    ));
                }
                primary_key = true;
                self.advance();
                pkeys = self.expect_primary_key()?;
            } else {
                let field = self.expect_identifier()?;
                let ftype = self.expect_identifier()?;
                let vtype = match ftype.as_str() {
                    "int64" => ValueType::TypeI64,
                    "string" => ValueType::TypeStr,
                    _ => {
                        return Err(VaultError::ParsingError(
                            ParsingError::ExpectedIntegerOrString,
                        ));
                    }
                };
                cols.push(Column::new(field, vtype));
            }
            expect_comma = true;
        }
        if !primary_key {
            Err(VaultError::ParsingError(ParsingError::MissingPrimaryKeys))
        } else {
            Ok((pkeys, cols))
        }
    }
    fn expect_primary_key(&mut self) -> Result<Vec<String>, VaultError> {
        self.expect_keyword(Keyword::KEY)?;
        self.expect_lparen()?;

        let pkeys = self.expect_comma_lists(Self::expect_identifier)?;
        self.expect_rparen()?;
        Ok(pkeys)
    }
    pub(super) fn expect_insert_values(&mut self) -> Result<Vec<Cell>, VaultError> {
        self.expect_lparen()?;
        let vals = self.expect_comma_lists(Self::expect_value)?;
        self.expect_rparen()?;
        Ok(vals)
    }
    pub(super) fn expect_value(&mut self) -> Result<Cell, VaultError> {
        match self.current() {
            Some(SpannedToken {
                kind: Token::Integer(int),
                ..
            }) => {
                let i = *int;
                self.advance();
                Ok(Cell::new(CellType::TypeI64(i)))
            }
            Some(SpannedToken {
                kind: Token::String(str),
                ..
            }) => {
                let str = str.clone();
                self.advance();
                Ok(Cell::new(CellType::TypeStr(str)))
            }
            _ => Err(VaultError::ParsingError(
                ParsingError::ExpectedIntegerOrString,
            )),
        }
    }
    pub(super) fn expect_keyword(&mut self, expected: Keyword) -> Result<(), VaultError> {
        match self.current() {
            Some(SpannedToken {
                kind: Token::Keyword(kw),
                ..
            }) if kw == &expected => {
                self.advance();
                Ok(())
            }
            _ => Err(VaultError::ParsingError(ParsingError::ExpectedKeyword {
                kw: expected,
            })),
        }
    }
    pub(super) fn expect_identifier(&mut self) -> Result<String, VaultError> {
        match self.current() {
            Some(SpannedToken {
                kind: Token::Identifier(idn),
                ..
            }) => {
                let name = idn.clone();
                self.advance();
                Ok(name)
            }
            _ => Err(VaultError::ParsingError(ParsingError::ExpectedIdentifier)),
        }
    }
    pub(super) fn expect_equal(&mut self) -> Result<NamedCell, VaultError> {
        let column = self.expect_identifier()?;
        match self.current() {
            Some(SpannedToken {
                kind: Token::Compare(Comparator::Equal),
                ..
            }) => {
                self.advance();
            }
            _ => {
                return Err(VaultError::ParsingError(ParsingError::ExpectedToken {
                    tok: "=".to_string(),
                }));
            }
        }
        match self.current() {
            Some(SpannedToken {
                kind: Token::Integer(int),
                ..
            }) => {
                let i = *int;
                self.advance();
                Ok(NamedCell::new(column, Cell::new(CellType::TypeI64(i))))
            }
            Some(SpannedToken {
                kind: Token::String(str),
                ..
            }) => {
                let s = str.clone();
                self.advance();
                Ok(NamedCell::new(column, Cell::new(CellType::TypeStr(s))))
            }
            _ => Err(VaultError::ParsingError(
                ParsingError::ExpectedIntegerOrString,
            )),
        }
    }
    pub(super) fn expect_comma_lists<T, F>(
        &mut self,
        mut parse_item: F,
    ) -> Result<Vec<T>, VaultError>
    where
        F: FnMut(&mut Parser) -> Result<T, VaultError>,
    {
        let mut items = Vec::new();
        items.push(parse_item(self)?);
        while let Some(SpannedToken {
            kind: Token::Comma, ..
        }) = self.current()
        {
            self.advance();
            items.push(parse_item(self)?);
        }
        Ok(items)
    }
}
