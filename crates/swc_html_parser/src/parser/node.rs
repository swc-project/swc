use std::{
    cell::{Cell, RefCell},
    fmt, mem,
    rc::{Rc, Weak},
};

use swc_atoms::Atom;
use swc_common::Span;
use swc_html_ast::*;

#[derive(Debug, Clone)]
pub struct TokenAndInfo {
    pub span: Span,
    pub acknowledged: bool,
    pub token: Token,
}

#[derive(Debug, Default, Clone)]
pub struct TextData {
    pub data: String,
    /// `None` when `raw` is identical to `data`.
    pub raw: Option<String>,
}

impl TextData {
    pub fn new(c: char, raw_c: &Option<Raw>) -> Self {
        let mut data = String::new();
        data.push(c);

        let raw = match raw_c {
            Some(Raw::Same) => None,
            Some(Raw::Atom(raw_c)) => Some(raw_c.to_string()),
            None => Some(String::new()),
        };

        Self { data, raw }
    }

    pub fn push(&mut self, c: char, raw_c: &Option<Raw>) {
        match (&mut self.raw, raw_c) {
            (None, Some(Raw::Same)) => {
                self.data.push(c);
            }
            (None, Some(Raw::Atom(raw_c))) => {
                let mut raw = String::with_capacity(self.data.len() + raw_c.len());
                raw.push_str(&self.data);
                raw.push_str(raw_c);
                self.raw = Some(raw);
                self.data.push(c);
            }
            (None, None) => {
                self.raw = Some(self.data.clone());
                self.data.push(c);
            }
            (Some(raw), Some(Raw::Same)) => {
                self.data.push(c);
                raw.push(c);
            }
            (Some(raw), Some(Raw::Atom(raw_c))) => {
                self.data.push(c);
                raw.push_str(raw_c);
            }
            (Some(_), None) => {
                self.data.push(c);
            }
        }
    }
}

#[derive(Debug, Clone)]
pub enum Data {
    Document {
        mode: RefCell<DocumentMode>,
    },
    DocumentType {
        name: Option<Atom>,
        public_id: Option<Atom>,
        system_id: Option<Atom>,
        raw: Option<Atom>,
    },
    Element {
        namespace: Namespace,
        tag_name: Atom,
        attributes: RefCell<Vec<Attribute>>,
        is_self_closing: bool,
    },
    Text(RefCell<TextData>),
    Comment {
        data: Atom,
        raw: Option<Atom>,
    },
}

pub struct Node {
    pub parent: Cell<Option<WeakNode>>,
    pub children: RefCell<Vec<RcNode>>,
    pub data: Data,
    pub start_span: RefCell<Span>,
    pub end_span: RefCell<Option<Span>>,
}

impl Node {
    /// Create a new node from its contents
    pub fn new(data: Data, span: Span) -> Rc<Self> {
        Rc::new(Node {
            parent: Cell::new(None),
            children: RefCell::new(Vec::new()),
            start_span: RefCell::new(span),
            end_span: RefCell::new(None),
            data,
        })
    }
}

impl Drop for Node {
    fn drop(&mut self) {
        let mut nodes = mem::take(&mut *self.children.borrow_mut());

        while let Some(node) = nodes.pop() {
            let children = mem::take(&mut *node.children.borrow_mut());

            nodes.extend(children);
        }
    }
}

impl fmt::Debug for Node {
    fn fmt(&self, fmt: &mut fmt::Formatter) -> fmt::Result {
        fmt.debug_struct("Node")
            .field("data", &self.data)
            .field("children", &self.children)
            .finish()
    }
}

pub type RcNode = Rc<Node>;
type WeakNode = Weak<Node>;
