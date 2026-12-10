use terrane_ir_interop::variants::{self, Extraction, FieldSlot, Layout, Scalar};

use super::{
    BTreeMap, HashMap, Id, Item, ItemSummary, ProjectedBoundaryCapabilities, ProjectedEnumPayload,
    ProjectedEnumPayloadConversion, ProjectedEnumPayloadOperation, ProjectedEnumPayloadStyle,
    ProjectedEnumVariant, ProjectedEnumVariantStyle, ProjectedField, ProjectedFieldConversion,
    ProjectedGenericParameter, ProjectedItem, ProjectedKind, ProjectedType, project_type,
    render_rust_type,
};

pub(super) fn project_variant(
    name: &str,
    layout: Layout<'_>,
    index: &HashMap<Id, Item>,
    paths: &HashMap<Id, ItemSummary>,
    generics: &BTreeMap<String, ProjectedType>,
) -> ProjectedEnumVariant {
    let style = match layout {
        Layout::Unit => ProjectedEnumVariantStyle::Unit,
        Layout::Single(_) | Layout::Positional(_) => ProjectedEnumVariantStyle::Tuple,
        Layout::Named { .. } => ProjectedEnumVariantStyle::Struct,
    };
    let projected = if matches!(layout, Layout::Named { stripped: true, .. }) {
        Err("payload enum variant fields are stripped".to_owned())
    } else {
        project_enum_payload_fields(layout, false, index, paths, generics)
    };
    let (fields, unavailable_reason) = match projected {
        Ok(fields) => (fields, None),
        Err(reason) => (Vec::new(), Some(reason)),
    };
    ProjectedEnumVariant {
        name: name.to_owned(),
        style,
        fields,
        constructible: unavailable_reason.is_none(),
        unavailable_reason,
    }
}

pub(super) fn project_enum_payload(
    field: Option<Id>,
    index: &HashMap<Id, Item>,
    paths: &HashMap<Id, ItemSummary>,
    generics: &BTreeMap<String, ProjectedType>,
) -> Result<ProjectedEnumPayloadProjection, String> {
    let ty = variants::single_field(field, index).map_err(|error| error.reason().to_owned())?;
    let projected = project_type(ty, index, paths, generics)?;
    let rust_type = render_rust_type(ty, index, paths, generics)?;
    let conversions = if matches!(projected, ProjectedType::Foreign { .. }) {
        variants::boundary_conversions(ty, index, paths)
    } else {
        variants::BoundaryConversions::default()
    };
    let (constructor_type, constructor_conversion) = conversions.constructor().map_or_else(
        || (projected.clone(), ProjectedEnumPayloadConversion::Identity),
        |scalar| {
            (
                projected_scalar(scalar),
                ProjectedEnumPayloadConversion::Into,
            )
        },
    );
    let (extraction_type, extraction_conversion) = match conversions.extraction() {
        Some((scalar, edge)) => (projected_scalar(scalar), projected_extraction(scalar, edge)),
        None => (projected, ProjectedEnumPayloadConversion::Identity),
    };
    Ok((
        constructor_type,
        constructor_conversion,
        extraction_type,
        extraction_conversion,
        rust_type,
        None,
    ))
}

fn projected_scalar(scalar: Scalar) -> ProjectedType {
    match scalar {
        Scalar::String => ProjectedType::String,
        Scalar::Bytes => ProjectedType::Bytes,
    }
}

pub(super) fn projected_extraction(
    scalar: Scalar,
    edge: Extraction,
) -> ProjectedEnumPayloadConversion {
    match (scalar, edge) {
        (Scalar::String, Extraction::AsRef) => ProjectedEnumPayloadConversion::AsRefString,
        (Scalar::String, Extraction::Deref) => ProjectedEnumPayloadConversion::DerefString,
        (Scalar::Bytes, Extraction::AsRef) => ProjectedEnumPayloadConversion::AsRefBytes,
        (Scalar::Bytes, Extraction::Deref) => ProjectedEnumPayloadConversion::DerefBytes,
    }
}

fn project_enum_payload_fields(
    layout: Layout<'_>,
    payload_record: bool,
    index: &HashMap<Id, Item>,
    paths: &HashMap<Id, ItemSummary>,
    generics: &BTreeMap<String, ProjectedType>,
) -> Result<Vec<ProjectedField>, String> {
    layout
        .fields()
        .map(|slot| {
            let field = slot
                .resolve(index)
                .map_err(|error| error.reason().to_owned())?;
            let (name, rust_name) = match slot {
                FieldSlot::Positional { position, .. } => {
                    let rust_name = position.to_string();
                    let name = if payload_record {
                        format!("item-n{position}")
                    } else {
                        rust_name.clone()
                    };
                    (name, rust_name)
                }
                FieldSlot::Named(_) => {
                    let name = field.name.expect("named field has a name");
                    (name.to_owned(), name.to_owned())
                }
            };
            let ty = project_type(field.ty, index, paths, generics)?;
            let conversion = enum_payload_field_conversion(&ty).ok_or_else(|| {
                format!("payload enum variant field `{rust_name}` has no owned field conversion")
            })?;
            Ok(ProjectedField {
                name: if crate::syntax::is_keyword(&name) {
                    format!("{name}-value")
                } else {
                    name.replace('_', "-")
                },
                rust_name,
                ty,
                rust_type: render_rust_type(field.ty, index, paths, generics)?,
                conversion,
            })
        })
        .collect()
}

fn enum_payload_field_conversion(ty: &ProjectedType) -> Option<ProjectedFieldConversion> {
    if ty.is_terrane_scalar() || matches!(ty, ProjectedType::None | ProjectedType::Foreign { .. }) {
        Some(ProjectedFieldConversion::Identity)
    } else if matches!(ty, ProjectedType::Optional(inner) if enum_payload_field_conversion(inner) == Some(ProjectedFieldConversion::Identity))
    {
        Some(ProjectedFieldConversion::OptionalOwned)
    } else {
        None
    }
}
type ProjectedEnumPayloadProjection = (
    ProjectedType,
    ProjectedEnumPayloadConversion,
    ProjectedType,
    ProjectedEnumPayloadConversion,
    String,
    Option<ProjectedEnumPayloadOperation>,
);

type ProjectedEnumPayloadItem = (ProjectedItem, ProjectedEnumPayloadProjection);

#[expect(
    clippy::too_many_arguments,
    reason = "the payload item preserves its complete enum owner and source identity"
)]
pub(super) fn project_multi_enum_payload(
    namespace: &str,
    enum_name: &str,
    owner_rust_path: &str,
    variant: &str,
    docs: Option<String>,
    style: ProjectedEnumPayloadStyle,
    layout: Layout<'_>,
    index: &HashMap<Id, Item>,
    paths: &HashMap<Id, ItemSummary>,
    generics: &BTreeMap<String, ProjectedType>,
) -> Result<ProjectedEnumPayloadItem, String> {
    let fields = project_enum_payload_fields(layout, true, index, paths, generics)?;
    let generic_parameters = generics
        .iter()
        .filter(|(name, ty)| {
            matches!(ty, ProjectedType::Generic(_))
                && fields.iter().any(|field| field.ty.contains_generic(name))
        })
        .map(|(name, _)| ProjectedGenericParameter {
            name: name.clone(),
            input_selected: true,
            rust_bounds: Vec::new(),
            default: None,
        })
        .collect::<Vec<_>>();
    let payload_name = format!("{enum_name}-{variant}");
    let payload_rust_path = format!("{owner_rust_path}::{variant}#payload");
    let payload_type = ProjectedType::Foreign {
        rust_path: payload_rust_path.clone(),
        name: payload_name.clone(),
        base_rust_path: payload_rust_path.clone(),
        arguments: generic_parameters
            .iter()
            .map(|parameter| ProjectedType::Generic(parameter.name.clone()))
            .collect(),
    };
    let operation = ProjectedEnumPayloadOperation {
        style,
        fields: fields.iter().map(|field| field.rust_name.clone()).collect(),
    };
    let item = ProjectedItem {
        namespace: namespace.to_owned(),
        name: payload_name,
        rust_path: payload_rust_path.clone(),
        docs,
        kind: ProjectedKind::ForeignType {
            constructor: None,
            methods: Vec::new(),
            static_methods: Vec::new(),
            constants: Vec::new(),
            boundary: ProjectedBoundaryCapabilities::default(),
            fields,
            borrowed_view: false,
            native_view_type: None,
            enum_payload: Some(ProjectedEnumPayload {
                owner_rust_path: owner_rust_path.to_owned(),
                variant: variant.to_owned(),
                style,
            }),
            generic_parameters,
            displayable: false,
            cloneable: false,
            copyable: false,
            send: false,
            sync: false,
        },
    };
    Ok((
        item,
        (
            payload_type.clone(),
            ProjectedEnumPayloadConversion::Identity,
            payload_type,
            ProjectedEnumPayloadConversion::Identity,
            payload_rust_path,
            Some(operation),
        ),
    ))
}
