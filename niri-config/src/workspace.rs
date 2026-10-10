use knuffel::errors::DecodeError;

use crate::LayoutPart;

#[derive(knuffel::Decode, Debug, Clone, PartialEq)]
pub struct Workspace {
    #[knuffel(argument)]
    pub name: WorkspaceName,
    #[knuffel(children(name = "open-on-output"), unwrap(argument))]
    pub open_on_output: Vec<String>,
    #[knuffel(child)]
    pub layout: Option<WorkspaceLayoutPart>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WorkspaceName(pub String);

/// Layout overrides for whichever workspace currently sits at an index on its monitor.
///
/// Declared as `workspace 3 { layout { ... } }`. Unlike a named workspace this creates nothing and
/// persists nothing: it follows the workspace's current position, like `focus-workspace 3`.
#[derive(knuffel::Decode, Debug, Clone, PartialEq)]
pub struct WorkspaceIndexRule {
    #[knuffel(argument)]
    pub index: WorkspaceIndex,
    #[knuffel(child)]
    pub layout: Option<WorkspaceLayoutPart>,
}

/// 1-based workspace index, as in `focus-workspace 3`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct WorkspaceIndex(pub u8);

#[derive(Debug, Clone, PartialEq)]
pub struct WorkspaceLayoutPart(pub LayoutPart);

impl<S: knuffel::traits::ErrorSpan> knuffel::Decode<S> for WorkspaceLayoutPart {
    fn decode_node(
        node: &knuffel::ast::SpannedNode<S>,
        ctx: &mut knuffel::decode::Context<S>,
    ) -> Result<Self, DecodeError<S>> {
        for child in node.children() {
            let name = &**child.node_name;

            // Check for disallowed properties.
            //
            // - empty-workspace-above-first is a monitor-level concept.
            // - insert-hint customization could make sense for workspaces, however currently it is
            //   also handled at the monitor level (since insert hints in-between workspaces are a
            //   monitor-level concept), so for now this config option would do nothing.
            if matches!(name, "empty-workspace-above-first" | "insert-hint") {
                ctx.emit_error(DecodeError::unexpected(
                    child,
                    "node",
                    format!("node `{name}` is not allowed inside `workspace.layout`"),
                ));
            }
        }

        LayoutPart::decode_node(node, ctx).map(Self)
    }
}

impl<S: knuffel::traits::ErrorSpan> knuffel::DecodeScalar<S> for WorkspaceName {
    fn type_check(
        type_name: &Option<knuffel::span::Spanned<knuffel::ast::TypeName, S>>,
        ctx: &mut knuffel::decode::Context<S>,
    ) {
        if let Some(type_name) = &type_name {
            ctx.emit_error(DecodeError::unexpected(
                type_name,
                "type name",
                "no type name expected for this node",
            ));
        }
    }

    fn raw_decode(
        val: &knuffel::span::Spanned<knuffel::ast::Literal, S>,
        ctx: &mut knuffel::decode::Context<S>,
    ) -> Result<WorkspaceName, DecodeError<S>> {
        #[derive(Debug)]
        struct WorkspaceNameSet(Vec<String>);
        match &**val {
            knuffel::ast::Literal::String(ref s) => {
                let mut name_set: Vec<String> = match ctx.get::<WorkspaceNameSet>() {
                    Some(h) => h.0.clone(),
                    None => Vec::new(),
                };

                if name_set.iter().any(|name| name.eq_ignore_ascii_case(s)) {
                    ctx.emit_error(DecodeError::unexpected(
                        val,
                        "named workspace",
                        format!("duplicate named workspace: {s}"),
                    ));
                    return Ok(Self(String::new()));
                }

                name_set.push(s.to_string());
                ctx.set(WorkspaceNameSet(name_set));
                Ok(Self(s.clone().into()))
            }
            _ => {
                ctx.emit_error(DecodeError::unsupported(
                    val,
                    "workspace names must be strings",
                ));
                Ok(Self(String::new()))
            }
        }
    }
}

impl<S: knuffel::traits::ErrorSpan> knuffel::DecodeScalar<S> for WorkspaceIndex {
    fn type_check(
        type_name: &Option<knuffel::span::Spanned<knuffel::ast::TypeName, S>>,
        ctx: &mut knuffel::decode::Context<S>,
    ) {
        if let Some(type_name) = &type_name {
            ctx.emit_error(DecodeError::unexpected(
                type_name,
                "type name",
                "no type name expected for this node",
            ));
        }
    }

    fn raw_decode(
        val: &knuffel::span::Spanned<knuffel::ast::Literal, S>,
        ctx: &mut knuffel::decode::Context<S>,
    ) -> Result<WorkspaceIndex, DecodeError<S>> {
        #[derive(Debug)]
        struct WorkspaceIndexSet(Vec<u8>);
        match &**val {
            knuffel::ast::Literal::Int(ref value) => {
                let index = match u8::try_from(value) {
                    Ok(index) if index >= 1 => index,
                    Ok(_) => {
                        ctx.emit_error(DecodeError::conversion(
                            val,
                            "workspace index must be 1 or greater",
                        ));
                        return Ok(Self(1));
                    }
                    Err(e) => {
                        ctx.emit_error(DecodeError::conversion(val, e));
                        return Ok(Self(1));
                    }
                };

                let mut index_set: Vec<u8> = match ctx.get::<WorkspaceIndexSet>() {
                    Some(h) => h.0.clone(),
                    None => Vec::new(),
                };

                if index_set.contains(&index) {
                    ctx.emit_error(DecodeError::unexpected(
                        val,
                        "workspace index",
                        format!("duplicate workspace index: {index}"),
                    ));
                    return Ok(Self(index));
                }

                index_set.push(index);
                ctx.set(WorkspaceIndexSet(index_set));
                Ok(Self(index))
            }
            _ => {
                ctx.emit_error(DecodeError::unsupported(
                    val,
                    "workspace indices must be integers",
                ));
                Ok(Self(1))
            }
        }
    }
}
