use super::*;

pub fn audit_contour_hierarchy(
    contours: &Contours,
    hierarchy: &[ContourHierarchyEntry],
) -> ContourHierarchyAudit {
    let mut audit = ContourHierarchyAudit {
        contour_count: contours.items.len(),
        hierarchy_count: hierarchy.len(),
        external_count: 0,
        hole_count: 0,
        invalid_parent_refs: 0,
        invalid_sibling_refs: 0,
        valid_suzuki_abe_style_hierarchy: false,
    };
    for (index, entry) in hierarchy.iter().enumerate() {
        if entry.parent.is_none() && !entry.is_hole {
            audit.external_count += 1;
        }
        if entry.is_hole {
            audit.hole_count += 1;
            if entry.parent.is_none() {
                audit.invalid_parent_refs += 1;
            }
        }
        for reference in [entry.parent, entry.first_child] {
            if reference.is_some_and(|reference| reference >= hierarchy.len() || reference == index)
            {
                audit.invalid_parent_refs += 1;
            }
        }
        if entry
            .next_sibling
            .is_some_and(|reference| reference >= hierarchy.len() || reference == index)
        {
            audit.invalid_sibling_refs += 1;
        }
    }
    audit.valid_suzuki_abe_style_hierarchy = audit.contour_count == audit.hierarchy_count
        && audit.invalid_parent_refs == 0
        && audit.invalid_sibling_refs == 0;
    audit
}
