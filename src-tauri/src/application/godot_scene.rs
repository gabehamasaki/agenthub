//! Reads a Godot text scene (`.tscn`) without opening Godot, to show the tree of nodes.

use std::collections::HashMap;

const MAX_NODES: usize = 300;
const MAX_PROPERTY_LINES: usize = 40;
const MAX_LINE_LENGTH: usize = 200;

struct Section {
    tag: String,
    attributes: HashMap<String, String>,
    body: Vec<String>,
}

struct Node {
    path: String,
    name: String,
    kind: Option<String>,
    script: Option<String>,
    instance: Option<String>,
    groups: Option<String>,
    properties: Vec<String>,
}

/// With `node`, the properties of that node (a path from the root, `.` for the root) instead of the tree.
pub fn describe_scene(scene_path: &str, text: &str, node: Option<&str>) -> Result<String, String> {
    let sections = parse_sections(text);
    let resources = external_resources(&sections);
    let nodes = read_nodes(&sections, &resources);
    if nodes.is_empty() {
        return Err("this file has no nodes: it is not a text scene".into());
    }
    let connections = read_connections(&sections);
    match node.map(str::trim).filter(|node| !node.is_empty()) {
        Some(node) => describe_node(&nodes, node),
        None => Ok(describe_tree(scene_path, &nodes, &connections)),
    }
}

fn describe_tree(scene_path: &str, nodes: &[Node], connections: &[String]) -> String {
    let mut text = format!("{scene_path}: {} nodes\n", nodes.len());
    for node in nodes.iter().take(MAX_NODES) {
        let depth = if node.path == "." {
            0
        } else {
            node.path.matches('/').count() + 1
        };
        let mut line = format!("{}{}", "  ".repeat(depth), node.name);
        match (&node.kind, &node.instance) {
            (Some(kind), _) => line.push_str(&format!(" ({kind})")),
            (None, Some(instance)) => line.push_str(&format!(" (instance {instance})")),
            (None, None) => {}
        }
        if let Some(script) = &node.script {
            line.push_str(&format!(" script={script}"));
        }
        if let Some(groups) = &node.groups {
            line.push_str(&format!(" groups={groups}"));
        }
        text.push_str(&line);
        text.push('\n');
    }
    if nodes.len() > MAX_NODES {
        text.push_str(&format!("... {} more nodes\n", nodes.len() - MAX_NODES));
    }
    if !connections.is_empty() {
        text.push_str("Connections:\n");
        for connection in connections {
            text.push_str(&format!("- {connection}\n"));
        }
    }
    text.push_str("Ask for one node with `node` (a path from the root) to see its properties.");
    text
}

fn describe_node(nodes: &[Node], wanted: &str) -> Result<String, String> {
    let node = nodes
        .iter()
        .find(|node| node.path == wanted || (wanted == "." && node.path == "."))
        .ok_or_else(|| {
            let known: Vec<&str> = nodes
                .iter()
                .take(20)
                .map(|node| node.path.as_str())
                .collect();
            format!(
                "no node at \"{wanted}\". Paths start at the root, which is \".\": {}",
                known.join(", ")
            )
        })?;
    let mut text = format!(
        "{} ({})",
        node.name,
        node.kind.as_deref().unwrap_or("instance")
    );
    if let Some(instance) = &node.instance {
        text.push_str(&format!(" instance of {instance}"));
    }
    if let Some(script) = &node.script {
        text.push_str(&format!(" script={script}"));
    }
    if node.properties.is_empty() {
        text.push_str("\nNo properties are set: all have the default value.");
        return Ok(text);
    }
    for line in node.properties.iter().take(MAX_PROPERTY_LINES) {
        text.push_str(&format!("\n{}", cut(line)));
    }
    if node.properties.len() > MAX_PROPERTY_LINES {
        text.push_str(&format!(
            "\n... {} more lines",
            node.properties.len() - MAX_PROPERTY_LINES
        ));
    }
    Ok(text)
}

fn cut(line: &str) -> String {
    if line.chars().count() <= MAX_LINE_LENGTH {
        return line.to_owned();
    }
    let kept: String = line.chars().take(MAX_LINE_LENGTH).collect();
    format!("{kept}...")
}

fn parse_sections(text: &str) -> Vec<Section> {
    let mut sections: Vec<Section> = Vec::new();
    for line in text.lines() {
        if line.starts_with('[') {
            if let Some((tag, attributes)) = parse_header(line) {
                sections.push(Section {
                    tag,
                    attributes,
                    body: Vec::new(),
                });
                continue;
            }
        }
        let Some(section) = sections.last_mut() else {
            continue;
        };
        if !line.trim().is_empty() {
            section.body.push(line.trim_end().to_owned());
        }
    }
    sections
}

/// `[node name="A" type="B" parent="."]`: the tag and its attributes, values without quotes.
fn parse_header(line: &str) -> Option<(String, HashMap<String, String>)> {
    let inner = line.trim().strip_prefix('[')?;
    let tag_end = inner.find(|c: char| c.is_whitespace() || c == ']')?;
    let tag = inner[..tag_end].to_owned();
    let mut attributes = HashMap::new();
    let mut rest = inner[tag_end..].trim_start();
    while !rest.is_empty() && !rest.starts_with(']') {
        let equals = rest.find('=')?;
        let key = rest[..equals].trim().to_owned();
        let (value, after) = read_value(rest[equals + 1..].trim_start());
        attributes.insert(key, value);
        rest = after.trim_start();
    }
    Some((tag, attributes))
}

/// A quoted string (unquoted), or a bare value up to the next space, keeping `(..)` and `[..]` whole.
fn read_value(text: &str) -> (String, &str) {
    if let Some(quoted) = text.strip_prefix('"') {
        let mut value = String::new();
        let mut escaped = false;
        for (index, c) in quoted.char_indices() {
            if escaped {
                value.push(c);
                escaped = false;
            } else if c == '\\' {
                escaped = true;
            } else if c == '"' {
                return (value, &quoted[index + 1..]);
            } else {
                value.push(c);
            }
        }
        return (value, "");
    }
    let (mut depth, mut in_string) = (0_i32, false);
    for (index, c) in text.char_indices() {
        match c {
            '"' => in_string = !in_string,
            '(' | '[' | '{' if !in_string => depth += 1,
            ')' | '}' if !in_string => depth -= 1,
            ']' if !in_string && depth == 0 => return (text[..index].to_owned(), &text[index..]),
            ']' if !in_string => depth -= 1,
            c if c.is_whitespace() && !in_string && depth == 0 => {
                return (text[..index].to_owned(), &text[index..]);
            }
            _ => {}
        }
    }
    (text.to_owned(), "")
}

fn external_resources(sections: &[Section]) -> HashMap<String, String> {
    sections
        .iter()
        .filter(|section| section.tag == "ext_resource")
        .filter_map(|section| {
            let id = section.attributes.get("id")?;
            let path = section.attributes.get("path")?;
            Some((id.clone(), path.clone()))
        })
        .collect()
}

/// `ExtResource("1_ab")` to the path it stands for.
fn resolve(value: &str, resources: &HashMap<String, String>) -> Option<String> {
    let id = value
        .strip_prefix("ExtResource(")?
        .strip_suffix(')')?
        .trim()
        .trim_matches('"');
    resources.get(id).cloned()
}

fn read_nodes(sections: &[Section], resources: &HashMap<String, String>) -> Vec<Node> {
    sections
        .iter()
        .filter(|section| section.tag == "node")
        .map(|section| {
            let name = section.attributes.get("name").cloned().unwrap_or_default();
            let path = match section.attributes.get("parent").map(String::as_str) {
                None => ".".to_owned(),
                Some(".") => name.clone(),
                Some(parent) => format!("{parent}/{name}"),
            };
            let mut properties = Vec::new();
            let mut script = None;
            for line in &section.body {
                if let Some(value) = line.strip_prefix("script = ") {
                    script = resolve(value, resources).or_else(|| Some(value.to_owned()));
                }
                properties.push(line.clone());
            }
            Node {
                path,
                name,
                kind: section.attributes.get("type").cloned(),
                script,
                instance: section
                    .attributes
                    .get("instance")
                    .map(|value| resolve(value, resources).unwrap_or_else(|| value.clone())),
                groups: section.attributes.get("groups").cloned(),
                properties,
            }
        })
        .collect()
}

fn read_connections(sections: &[Section]) -> Vec<String> {
    sections
        .iter()
        .filter(|section| section.tag == "connection")
        .map(|section| {
            let attribute = |key: &str| section.attributes.get(key).map_or("?", String::as_str);
            format!(
                "{} {} -> {} {}()",
                attribute("from"),
                attribute("signal"),
                attribute("to"),
                attribute("method")
            )
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    const SCENE: &str = r#"[gd_scene load_steps=4 format=3 uid="uid://abc"]

[ext_resource type="Script" path="res://player.gd" id="1_p"]
[ext_resource type="PackedScene" path="res://level.tscn" id="2_l"]

[node name="Main" type="Node2D"]
position = Vector2(1, 2)

[node name="Player" type="CharacterBody2D" parent="." groups=["player", "hero"]]
script = ExtResource("1_p")
speed = 300.0

[node name="Sprite" type="Sprite2D" parent="Player"]

[node name="Level" parent="." instance=ExtResource("2_l")]

[connection signal="died" from="Player" to="." method="_on_player_died"]
"#;

    #[test]
    fn shows_the_tree_with_scripts_instances_groups_and_connections() {
        let text = describe_scene("res://main.tscn", SCENE, None).unwrap();
        let expected = [
            "res://main.tscn: 4 nodes",
            "Main (Node2D)",
            "  Player (CharacterBody2D) script=res://player.gd groups=[\"player\", \"hero\"]",
            "    Sprite (Sprite2D)",
            "  Level (instance res://level.tscn)",
        ];
        for line in &expected {
            assert!(text.contains(line), "missing {line:?} in\n{text}");
        }
        assert!(
            text.contains("- Player died -> . _on_player_died()"),
            "{text}"
        );
    }

    #[test]
    fn shows_the_properties_of_one_node() {
        let text = describe_scene("res://main.tscn", SCENE, Some("Player")).unwrap();
        assert!(text.contains("speed = 300.0"), "{text}");
        let root = describe_scene("res://main.tscn", SCENE, Some(".")).unwrap();
        assert!(root.contains("position = Vector2(1, 2)"));
        let missing = describe_scene("res://main.tscn", SCENE, Some("Nope")).unwrap_err();
        assert!(missing.contains("Player"), "{missing}");
    }

    #[test]
    fn refuses_a_file_that_is_not_a_scene() {
        assert!(describe_scene("res://a.tscn", "just text", None).is_err());
    }
}
