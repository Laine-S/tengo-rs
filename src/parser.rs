use crate::ast::*;
use crate::error::{Pos, SourceFile, SourceFileSet};
use crate::scanner::Scanner;
use crate::token::Token;

pub struct Parser<'a> {
    scanner: Scanner<'a>,
    tok: Token,
    lit: String,
    pos: Pos,
    expr_level: i32,
    sync_pos: Pos,
    sync_count: i32,
    pub errors: Vec<ParseErrorItem>,
}

#[derive(Debug, Clone)]
pub struct ParseErrorItem {
    pub pos: Pos,
    pub msg: String,
}

impl<'a> Parser<'a> {
    pub fn new(file: &'a mut SourceFile, src: &'a [u8]) -> Self {
        let mut scanner = Scanner::new(file, src);
        let (tok, lit, pos) = scanner.scan();
        Parser {
            scanner,
            tok,
            lit,
            pos,
            expr_level: 0,
            sync_pos: Pos::NO_POS,
            sync_count: 0,
            errors: Vec::new(),
        }
    }

    fn error(&mut self, pos: Pos, msg: String) {
        if self.sync_pos.is_valid() && pos.0 <= self.sync_pos.0 {
            self.sync_count += 1;
            if self.sync_count >= 10 {
                return;
            }
        } else {
            self.sync_pos = pos;
            self.sync_count = 0;
        }
        self.errors.push(ParseErrorItem { pos, msg });
    }

    fn next(&mut self) {
        let (tok, lit, pos) = self.scanner.scan();
        self.tok = tok;
        self.lit = lit;
        self.pos = pos;
    }

    fn expect(&mut self, tok: Token) -> Pos {
        let pos = self.pos;
        if self.tok != tok {
            self.error_expected(pos, tok.string());
        }
        self.next();
        pos
    }

    fn error_expected(&mut self, pos: Pos, msg: &str) {
        let mut m = format!("expected {}", msg);
        if pos == self.pos {
            match self.tok {
                Token::Semicolon if self.lit == "\n" => {
                    m += ", found newline";
                }
                _ => {
                    m += &format!(", found '{}'", self.tok.string());
                }
            }
        }
        self.error(pos, m);
    }

    fn expect_semicolon(&mut self) {
        if self.tok != Token::RParen && self.tok != Token::RBrace {
            match self.tok {
                Token::Comma => {
                    self.error(self.pos, "expected semicolon or newline, found ','".into());
                }
                Token::Semicolon => {
                    self.next();
                }
                _ => {
                    self.error_expected(self.pos, "semicolon or newline");
                    self.advance_to_sync();
                }
            }
        }
    }

    fn advance_to_sync(&mut self) {
        loop {
            match self.tok {
                Token::Break | Token::Continue | Token::For | Token::If |
                Token::Return | Token::Export | Token::Func | Token::EOF => return,
                _ => self.next(),
            }
        }
    }

    pub fn parse_file(&mut self) -> File {
        let stmts = self.parse_stmt_list();
        self.expect(Token::EOF);
        File {
            input_file: 0,
            stmts,
        }
    }

    fn parse_stmt_list(&mut self) -> Vec<Stmt> {
        let mut stmts = Vec::new();
        while self.tok != Token::RBrace && self.tok != Token::EOF {
            stmts.push(self.parse_stmt());
        }
        stmts
    }

    fn parse_stmt(&mut self) -> Stmt {
        match self.tok {
            Token::If => self.parse_if_stmt(),
            Token::For => self.parse_for_stmt(),
            Token::Export => self.parse_export_stmt(),
            Token::Return => self.parse_return_stmt(),
            Token::Break | Token::Continue => self.parse_branch_stmt(),
            Token::Semicolon => {
                let s = Stmt::Empty(EmptyStmt {
                    semicolon: self.pos,
                    implicit: self.lit == "\n",
                });
                self.next();
                s
            }
            _ => self.parse_simple_stmt(true),
        }
    }

    fn parse_simple_stmt(&mut self, expect_semi: bool) -> Stmt {
        let x = self.parse_expr();

        match self.tok {
            Token::Assign | Token::Define |
            Token::AddAssign | Token::SubAssign | Token::MulAssign |
            Token::QuoAssign | Token::RemAssign | Token::AndAssign |
            Token::OrAssign | Token::XorAssign | Token::ShlAssign |
            Token::ShrAssign | Token::AndNotAssign => {
                let tok = self.tok;
                let tok_pos = self.pos;
                self.next();

                // Handle multi-assign: a, b = x, y
                let lhs = self.parse_expr_list_or(x);
                let rhs = self.parse_expr_list();

                let stmt = Stmt::Assign(AssignStmt {
                    lhs,
                    rhs,
                    token: tok,
                    token_pos: tok_pos,
                });
                if expect_semi {
                    self.expect_semicolon();
                }
                stmt
            }
            Token::Inc => {
                let tok_pos = self.pos;
                self.next();
                let stmt = Stmt::IncDec(IncDecStmt {
                    expr: x,
                    token: Token::Inc,
                    token_pos: tok_pos,
                });
                if expect_semi {
                    self.expect_semicolon();
                }
                stmt
            }
            Token::Dec => {
                let tok_pos = self.pos;
                self.next();
                let stmt = Stmt::IncDec(IncDecStmt {
                    expr: x,
                    token: Token::Dec,
                    token_pos: tok_pos,
                });
                if expect_semi {
                    self.expect_semicolon();
                }
                stmt
            }
            _ => {
                let stmt = Stmt::Expr(ExprStmt { expr: x });
                if expect_semi {
                    self.expect_semicolon();
                }
                stmt
            }
        }
    }

    fn parse_expr_list_or(&mut self, first: Expr) -> Vec<Expr> {
        let list = vec![first];
        // Look back at the token before the assign token to find commas
        // Actually in the original Go code, the lhs is parsed as a list
        // For simplicity, just return the single expression
        list
    }

    fn parse_expr_list(&mut self) -> Vec<Expr> {
        let mut list = vec![self.parse_expr()];
        while self.tok == Token::Comma {
            self.next();
            list.push(self.parse_expr());
        }
        list
    }

    fn parse_expr(&mut self) -> Expr {
        let expr = self.parse_binary_expr(1);

        // Ternary conditional
        if self.tok == Token::Question {
            let question_pos = self.pos;
            self.next();
            let true_expr = self.parse_expr();
            let colon_pos = self.expect(Token::Colon);
            let false_expr = self.parse_expr();
            return Expr::CondExpr(CondExpr {
                cond: Box::new(expr),
                true_expr: Box::new(true_expr),
                false_expr: Box::new(false_expr),
                question_pos,
                colon_pos,
            });
        }
        expr
    }

    fn parse_binary_expr(&mut self, prec: i32) -> Expr {
        let x = self.parse_unary_expr();
        self.parse_binary_expr_with_lhs(x, prec)
    }

    fn parse_binary_expr_with_lhs(&mut self, lhs: Expr, prec: i32) -> Expr {
        let mut x = lhs;

        loop {
            let op = self.tok;
            let op_prec = op.precedence();
            if op_prec < prec {
                break;
            }
            let op_pos = self.pos;
            self.next();
            let y = self.parse_binary_expr(op_prec + 1);
            x = Expr::BinaryExpr(BinaryExpr {
                lhs: Box::new(x),
                rhs: Box::new(y),
                token: op,
                token_pos: op_pos,
            });
        }
        x
    }

    fn parse_unary_expr(&mut self) -> Expr {
        match self.tok {
            Token::Add | Token::Sub | Token::Not | Token::Xor => {
                let tok = self.tok;
                let tok_pos = self.pos;
                self.next();
                let x = self.parse_unary_expr();
                Expr::UnaryExpr(UnaryExpr {
                    token: tok,
                    token_pos: tok_pos,
                    expr: Box::new(x),
                })
            }
            _ => self.parse_primary_expr(),
        }
    }

    fn parse_primary_expr(&mut self) -> Expr {
        let mut x = self.parse_operand();

        loop {
            match self.tok {
                Token::Period => {
                    self.next();
                    let sel = self.parse_ident();
                    x = Expr::SelectorExpr(SelectorExpr {
                        expr: Box::new(x),
                        sel,
                    });
                }
                Token::LBrack => {
                    x = self.parse_index_or_slice(x);
                }
                Token::LParen => {
                    x = self.parse_call(x);
                }
                _ => break,
            }
        }
        x
    }

    fn parse_operand(&mut self) -> Expr {
        match self.tok {
            Token::Ident => {
                let ident = self.parse_ident();
                Expr::Ident(ident)
            }
            Token::Int => {
                let lit = self.lit.clone();
                let pos = self.pos;
                self.next();
                let value = parse_int_literal(&lit).unwrap_or(0);
                Expr::IntLit(IntLit {
                    value,
                    value_pos: pos,
                    literal: lit,
                })
            }
            Token::Float => {
                let lit = self.lit.clone();
                let pos = self.pos;
                self.next();
                let clean: String = lit.chars().filter(|&c| c != '_').collect();
                let value = clean.parse::<f64>().unwrap_or(0.0);
                Expr::FloatLit(FloatLit {
                    value,
                    value_pos: pos,
                    literal: lit,
                })
            }
            Token::Char => {
                let lit = self.lit.clone();
                let pos = self.pos;
                self.next();
                let value = parse_char_literal(&lit);
                Expr::CharLit(CharLit {
                    value,
                    value_pos: pos,
                    literal: lit,
                })
            }
            Token::String => {
                let lit = self.lit.clone();
                let pos = self.pos;
                self.next();
                let value = parse_string_literal(&lit);
                Expr::StringLit(StringLit {
                    value,
                    value_pos: pos,
                    literal: lit,
                })
            }
            Token::True => {
                let pos = self.pos;
                self.next();
                Expr::BoolLit(BoolLit { value: true, value_pos: pos })
            }
            Token::False => {
                let pos = self.pos;
                self.next();
                Expr::BoolLit(BoolLit { value: false, value_pos: pos })
            }
            Token::Undefined => {
                let pos = self.pos;
                self.next();
                Expr::UndefinedLit(UndefinedLit { token_pos: pos })
            }
            Token::Import => {
                let pos = self.pos;
                self.next();
                let lparen = self.expect(Token::LParen);
                if self.tok != Token::String {
                    self.error_expected(self.pos, "module name");
                    self.advance_to_sync();
                    return Expr::Bad(BadExpr { from: pos, to: self.pos });
                }
                let module_name = parse_string_literal(&self.lit);
                self.next();
                let rparen = self.expect(Token::RParen);
                Expr::ImportExpr(ImportExpr {
                    module_name,
                    token_pos: pos,
                    lparen,
                    rparen,
                })
            }
            Token::Error => {
                let pos = self.pos;
                self.next();
                let lparen = self.expect(Token::LParen);
                let expr = self.parse_expr();
                let rparen = self.expect(Token::RParen);
                Expr::ErrorExpr(ErrorExpr {
                    expr: Box::new(expr),
                    error_pos: pos,
                    lparen,
                    rparen,
                })
            }
            Token::Immutable => {
                let pos = self.pos;
                self.next();
                let lparen = self.expect(Token::LParen);
                let expr = self.parse_expr();
                let rparen = self.expect(Token::RParen);
                Expr::ImmutableExpr(ImmutableExpr {
                    expr: Box::new(expr),
                    token_pos: pos,
                    lparen,
                    rparen,
                })
            }
            Token::Func => {
                self.parse_func_lit()
            }
            Token::LParen => {
                let lparen = self.pos;
                self.next();
                self.expr_level += 1;
                let x = self.parse_expr();
                self.expr_level -= 1;
                let rparen = self.expect(Token::RParen);
                Expr::ParenExpr(ParenExpr {
                    expr: Box::new(x),
                    lparen,
                    rparen,
                })
            }
            Token::LBrack => {
                self.parse_array_lit()
            }
            Token::LBrace => {
                self.parse_map_lit()
            }
            _ => {
                let pos = self.pos;
                self.error_expected(pos, "operand");
                self.advance_to_sync();
                Expr::Bad(BadExpr { from: pos, to: self.pos })
            }
        }
    }

    fn parse_ident(&mut self) -> Ident {
        let name = if self.tok == Token::Ident {
            self.lit.clone()
        } else {
            self.expect(Token::Ident);
            String::new()
        };
        let pos = self.pos;
        self.next();
        Ident { name, name_pos: pos }
    }

    fn parse_func_lit(&mut self) -> Expr {
        let type_pos = self.pos;
        self.next(); // skip 'func'

        let params = if self.tok == Token::LParen {
            Some(self.parse_ident_list())
        } else {
            None
        };

        let body = self.parse_block_stmt();
        Expr::FuncLit(FuncLit {
            type_pos,
            params,
            body: Box::new(Stmt::Block(body)),
        })
    }

    fn parse_ident_list(&mut self) -> IdentList {
        let lparen = self.expect(Token::LParen);
        let mut list = Vec::new();
        let mut var_args = false;

        while self.tok != Token::RParen && self.tok != Token::EOF {
            if self.tok == Token::Ellipsis {
                var_args = true;
                self.next();
            }
            list.push(self.parse_ident());
            // Accept comma or semicolon (auto-inserted newline) as separator
            if self.tok == Token::Comma || self.tok == Token::Semicolon {
                self.next();
            } else if self.tok != Token::RParen {
                break;
            }
        }

        let rparen = self.expect(Token::RParen);
        IdentList {
            lparen,
            var_args,
            list,
            rparen,
        }
    }

    fn parse_block_stmt(&mut self) -> BlockStmt {
        let lbrace = self.expect(Token::LBrace);
        let stmts = self.parse_stmt_list();
        let rbrace = self.expect(Token::RBrace);
        BlockStmt { stmts, lbrace, rbrace }
    }

    fn parse_array_lit(&mut self) -> Expr {
        let lbrack = self.pos;
        self.next();

        let mut elements = Vec::new();
        while self.tok != Token::RBrack && self.tok != Token::EOF {
            elements.push(self.parse_expr());
            // Accept comma or semicolon (auto-inserted newline) as separator
            if self.tok == Token::Comma || self.tok == Token::Semicolon {
                self.next();
            } else if self.tok != Token::RBrack {
                break;
            }
        }
        let rbrack = self.expect(Token::RBrack);
        Expr::ArrayLit(ArrayLit { elements, lbrack, rbrack })
    }

    fn parse_map_lit(&mut self) -> Expr {
        let lbrace = self.pos;
        self.next();

        let mut elements = Vec::new();
        while self.tok != Token::RBrace && self.tok != Token::EOF {
            let key_pos = self.pos;
            let key = if self.tok == Token::Ident {
                let k = self.lit.clone();
                self.next();
                k
            } else if self.tok == Token::String {
                let k = parse_string_literal(&self.lit);
                self.next();
                k
            } else {
                self.error_expected(self.pos, "map key");
                self.next();
                String::new()
            };

            let colon_pos = self.expect(Token::Colon);
            let value = self.parse_expr();

            elements.push(MapElementLit {
                key,
                key_pos,
                colon_pos,
                value,
            });

            // Accept comma or semicolon (auto-inserted newline) as separator
            // This matches Go tengo's atComma behavior
            if self.tok == Token::Comma || self.tok == Token::Semicolon {
                self.next();
            } else if self.tok != Token::RBrace {
                break;
            }
        }

        let rbrace = self.expect(Token::RBrace);
        Expr::MapLit(MapLit { elements, lbrace, rbrace })
    }

    fn parse_index_or_slice(&mut self, expr: Expr) -> Expr {
        let lbrack = self.pos;
        self.next();

        self.expr_level += 1;

        if self.tok == Token::Colon {
            // Slice with no low: [:high]
            self.next();
            let high = if self.tok != Token::RBrack {
                Some(Box::new(self.parse_expr()))
            } else {
                None
            };
            self.expr_level -= 1;
            let rbrack = self.expect(Token::RBrack);
            return Expr::SliceExpr(SliceExpr {
                expr: Box::new(expr),
                lbrack,
                low: None,
                high,
                rbrack,
            });
        }

        let low = self.parse_expr();

        if self.tok == Token::Colon {
            // Slice: [low:high]
            self.next();
            let high = if self.tok != Token::RBrack {
                Some(Box::new(self.parse_expr()))
            } else {
                None
            };
            self.expr_level -= 1;
            let rbrack = self.expect(Token::RBrack);
            return Expr::SliceExpr(SliceExpr {
                expr: Box::new(expr),
                lbrack,
                low: Some(Box::new(low)),
                high,
                rbrack,
            });
        }

        self.expr_level -= 1;
        let rbrack = self.expect(Token::RBrack);
        Expr::IndexExpr(IndexExpr {
            expr: Box::new(expr),
            lbrack,
            index: Box::new(low),
            rbrack,
        })
    }

    fn parse_call(&mut self, func: Expr) -> Expr {
        let lparen = self.expect(Token::LParen);
        self.expr_level += 1;
        let mut args = Vec::new();
        let mut ellipsis = Pos::NO_POS;

        while self.tok != Token::RParen && self.tok != Token::EOF {
            args.push(self.parse_expr());
            if self.tok == Token::Ellipsis {
                ellipsis = self.pos;
                self.next();
            }
            // Accept comma or semicolon (auto-inserted newline) as separator
            if self.tok == Token::Comma || self.tok == Token::Semicolon {
                self.next();
            } else if self.tok != Token::RParen {
                break;
            }
        }
        self.expr_level -= 1;
        let rparen = self.expect(Token::RParen);
        Expr::CallExpr(CallExpr {
            func: Box::new(func),
            lparen,
            args,
            ellipsis,
            rparen,
        })
    }

    fn parse_if_stmt(&mut self) -> Stmt {
        let if_pos = self.expect(Token::If);

        // Optional init statement
        let (init, cond) = if self.tok == Token::LBrace {
            // No condition, just body: `if { ... }`
            (None, Expr::BoolLit(BoolLit { value: true, value_pos: if_pos }))
        } else {
            let s = self.parse_simple_stmt(false);
            if self.tok == Token::Semicolon {
                self.next();
                let cond = self.parse_expr();
                (Some(Box::new(s)), cond)
            } else {
                // No init, just condition
                match s {
                    Stmt::Expr(es) => (None, es.expr),
                    _ => {
                        self.error(if_pos, "expected boolean expression".into());
                        (None, Expr::BoolLit(BoolLit { value: true, value_pos: if_pos }))
                    }
                }
            }
        };

        let body = Box::new(Stmt::Block(self.parse_block_stmt()));

        let else_stmt = if self.tok == Token::Else {
            self.next();
            if self.tok == Token::If {
                Some(Box::new(self.parse_if_stmt()))
            } else {
                Some(Box::new(Stmt::Block(self.parse_block_stmt())))
            }
        } else {
            None
        };

        Stmt::If(IfStmt {
            if_pos,
            init,
            cond,
            body,
            else_stmt,
        })
    }

    fn parse_for_stmt(&mut self) -> Stmt {
        let for_pos = self.expect(Token::For);

        if self.tok == Token::LBrace {
            // Infinite loop: for { ... }
            let body = Box::new(Stmt::Block(self.parse_block_stmt()));
            return Stmt::For(ForStmt {
                for_pos,
                init: None,
                cond: None,
                post: None,
                body,
            });
        }

        // Check for for-in syntax
        if self.is_for_in() {
            return self.parse_for_in_stmt(for_pos);
        }

        // C-style for loop
        let s1 = if self.tok != Token::Semicolon {
            Some(self.parse_simple_stmt(false))
        } else {
            None
        };

        if self.tok == Token::LBrace {
            // for cond { ... }
            let cond = s1.and_then(|s| match s {
                Stmt::Expr(es) => Some(es.expr),
                _ => None,
            });
            let body = Box::new(Stmt::Block(self.parse_block_stmt()));
            return Stmt::For(ForStmt {
                for_pos,
                init: None,
                cond,
                post: None,
                body,
            });
        }

        self.expect(Token::Semicolon);

        let cond = if self.tok != Token::Semicolon {
            Some(self.parse_expr())
        } else {
            None
        };

        self.expect(Token::Semicolon);

        let post = if self.tok != Token::LBrace {
            Some(Box::new(self.parse_simple_stmt(false)))
        } else {
            None
        };

        let body = Box::new(Stmt::Block(self.parse_block_stmt()));

        Stmt::For(ForStmt {
            for_pos,
            init: s1.map(Box::new),
            cond,
            post,
            body,
        })
    }

    fn is_for_in(&self) -> bool {
        // Heuristic: `for key in` or `for key, val in`
        if self.tok == Token::Ident {
            // We need to look ahead
            true // simplified - the actual parse will handle it
        } else {
            false
        }
    }

    fn parse_for_in_stmt(&mut self, for_pos: Pos) -> Stmt {
        let key = self.parse_ident();

        let value = if self.tok == Token::Comma {
            self.next();
            Some(self.parse_ident())
        } else {
            None
        };

        if self.tok != Token::In {
            // It's actually a C-style for loop, not for-in
            // Reconstruct what we parsed as the init statement
            // This is a simplified version - rewrite as a c-style for
            let ident_expr = Expr::Ident(key);

            if self.tok == Token::Define || self.tok.is_assign_op() {
                let tok = self.tok;
                let tok_pos = self.pos;
                self.next();
                let rhs = self.parse_expr_list();
                let init = Stmt::Assign(AssignStmt {
                    lhs: vec![ident_expr],
                    rhs,
                    token: tok,
                    token_pos: tok_pos,
                });

                if self.tok == Token::LBrace {
                    let body = Box::new(Stmt::Block(self.parse_block_stmt()));
                    return Stmt::For(ForStmt {
                        for_pos,
                        init: None,
                        cond: Some(Expr::Ident(Ident { name: "".into(), name_pos: Pos::NO_POS })),
                        post: None,
                        body,
                    });
                }

                self.expect(Token::Semicolon);
                let cond = if self.tok != Token::Semicolon {
                    Some(self.parse_expr())
                } else {
                    None
                };
                self.expect(Token::Semicolon);
                let post = if self.tok != Token::LBrace {
                    Some(Box::new(self.parse_simple_stmt(false)))
                } else {
                    None
                };
                let body = Box::new(Stmt::Block(self.parse_block_stmt()));
                return Stmt::For(ForStmt {
                    for_pos,
                    init: Some(Box::new(init)),
                    cond,
                    post,
                    body,
                });
            }

            // Must be `for cond { ... }`
            // The ident is the start of a condition expression
            // Continue parsing it as a full expression (e.g., `for count < 3 { ... }`)
            let cond = if self.tok == Token::LBrace {
                ident_expr // Just `for ident { }`
            } else {
                // Continue parsing binary expression with ident as LHS
                self.parse_binary_expr_with_lhs(ident_expr, 1)
            };
            let body = Box::new(Stmt::Block(self.parse_block_stmt()));
            return Stmt::For(ForStmt {
                for_pos,
                init: None,
                cond: Some(cond),
                post: None,
                body,
            });
        }

        self.expect(Token::In);
        let iterable = self.parse_expr();
        let body = Box::new(Stmt::Block(self.parse_block_stmt()));

        // Go tengo convention: single variable for-in gets VALUE, not key.
        // `for v in arr` → key="_", value=v (v gets values)
        // `for i, v in arr` → key=i, value=v
        let (final_key, final_value) = if value.is_some() {
            (key, value)
        } else {
            let dummy_key = Ident { name: "_".into(), name_pos: key.name_pos };
            (dummy_key, Some(key))
        };

        Stmt::ForIn(ForInStmt {
            for_pos,
            key: final_key,
            value: final_value,
            iterable,
            body,
        })
    }

    fn parse_return_stmt(&mut self) -> Stmt {
        let return_pos = self.pos;
        self.next();

        let result = if self.tok != Token::Semicolon && self.tok != Token::RBrace {
            Some(self.parse_expr())
        } else {
            None
        };

        self.expect_semicolon();
        Stmt::Return(ReturnStmt { return_pos, result })
    }

    fn parse_export_stmt(&mut self) -> Stmt {
        let export_pos = self.pos;
        self.next();
        let result = self.parse_expr();
        self.expect_semicolon();
        Stmt::Export(ExportStmt { export_pos, result })
    }

    fn parse_branch_stmt(&mut self) -> Stmt {
        let tok = self.tok;
        let tok_pos = self.pos;
        self.next();

        let label = if self.tok == Token::Ident {
            Some(self.parse_ident())
        } else {
            None
        };

        self.expect_semicolon();
        Stmt::Branch(BranchStmt {
            token: tok,
            token_pos: tok_pos,
            label,
        })
    }
}

/// Parse file from source bytes.
pub fn parse_file(file_set: &mut SourceFileSet, filename: &str, src: &[u8]) -> Result<File, Vec<ParseErrorItem>> {
    let file_idx = file_set.add_file(filename.to_string(), src.len());
    let file = &mut file_set.files[file_idx];
    let mut parser = Parser::new(file, src);
    let file_ast = parser.parse_file();

    if parser.errors.is_empty() {
        Ok(file_ast)
    } else {
        Err(parser.errors)
    }
}

fn parse_int_literal(s: &str) -> Option<i64> {
    let clean: String = s.chars().filter(|&c| c != '_').collect();
    if clean.starts_with("0x") || clean.starts_with("0X") {
        i64::from_str_radix(&clean[2..], 16).ok()
    } else if clean.starts_with("0o") || clean.starts_with("0O") {
        i64::from_str_radix(&clean[2..], 8).ok()
    } else if clean.starts_with("0b") || clean.starts_with("0B") {
        i64::from_str_radix(&clean[2..], 2).ok()
    } else {
        clean.parse().ok()
    }
}

fn parse_char_literal(s: &str) -> char {
    if s.len() < 3 {
        return '\0';
    }
    // Strip quotes
    let inner = &s[1..s.len() - 1];
    if inner.starts_with('\\') {
        parse_escape(inner)
    } else {
        inner.chars().next().unwrap_or('\0')
    }
}

pub fn parse_string_literal(s: &str) -> String {
    if s.is_empty() {
        return String::new();
    }
    let quote = s.as_bytes()[0];
    if quote == b'`' {
        // Raw string
        return s[1..s.len() - 1].to_string();
    }
    // Quoted string - handle escapes
    let inner = &s[1..s.len().saturating_sub(1)];
    let mut result = String::new();
    let mut chars = inner.chars();
    while let Some(ch) = chars.next() {
        if ch == '\\' {
            if let Some(esc) = chars.next() {
                match esc {
                    'n' => result.push('\n'),
                    'r' => result.push('\r'),
                    't' => result.push('\t'),
                    '\\' => result.push('\\'),
                    '"' => result.push('"'),
                    '\'' => result.push('\''),
                    'a' => result.push('\x07'),
                    'b' => result.push('\x08'),
                    'f' => result.push('\x0C'),
                    'v' => result.push('\x0B'),
                    '0' => result.push('\0'),
                    'x' => {
                        let hex: String = chars.by_ref().take(2).collect();
                        if let Ok(val) = u8::from_str_radix(&hex, 16) {
                            result.push(val as char);
                        }
                    }
                    'u' => {
                        let hex: String = chars.by_ref().take(4).collect();
                        if let Ok(val) = u32::from_str_radix(&hex, 16) {
                            if let Some(c) = char::from_u32(val) {
                                result.push(c);
                            }
                        }
                    }
                    'U' => {
                        let hex: String = chars.by_ref().take(8).collect();
                        if let Ok(val) = u32::from_str_radix(&hex, 16) {
                            if let Some(c) = char::from_u32(val) {
                                result.push(c);
                            }
                        }
                    }
                    _ => {
                        result.push('\\');
                        result.push(esc);
                    }
                }
            }
        } else {
            result.push(ch);
        }
    }
    result
}

fn parse_escape(s: &str) -> char {
    if s.len() < 2 {
        return '\0';
    }
    match s.as_bytes()[1] {
        b'n' => '\n',
        b'r' => '\r',
        b't' => '\t',
        b'\\' => '\\',
        b'\'' => '\'',
        b'"' => '"',
        b'a' => '\x07',
        b'b' => '\x08',
        b'f' => '\x0C',
        b'v' => '\x0B',
        b'0' => '\0',
        b'x' => {
            let hex = &s[2..];
            u32::from_str_radix(hex, 16)
                .ok()
                .and_then(char::from_u32)
                .unwrap_or('\0')
        }
        b'u' => {
            let hex = &s[2..];
            u32::from_str_radix(hex, 16)
                .ok()
                .and_then(char::from_u32)
                .unwrap_or('\0')
        }
        _ => '\0',
    }
}
