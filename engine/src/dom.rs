use std::collections::HashMap;

pub enum NodeType {
    Text(String),
    Element(ElementData),
}

pub struct ElementData {
    pub tag_name: String,
    pub attributes: HashMap<String, String>,
}

pub struct Node {
    pub children: Vec<Node>,
    pub node_type: NodeType,
}
