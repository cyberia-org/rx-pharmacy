//! Pure-Rust pharmacy checklist and listing metadata.
//! Listing details are from Google Maps; catalog items are SAMPLE content.

pub const NAME: &str = "RX PHARMACY";
pub const CATEGORY: &str = "Pharmacy / Chemist";
pub const ADDRESS: &str = "68 IQ City Road, Bizra Sovapur Road, Durgapur, West Bengal 713206";
pub const PHONE: &str = "+91 93339 51145";
pub const MAPS_URL: &str = "https://maps.app.goo.gl/KeLMDsm7sgV675FG7?g_st=ac";

#[derive(Debug, Clone, PartialEq)]
pub struct RxItem {
    pub id: u32,
    pub name: &'static str,
    pub category: &'static str,
    pub note: &'static str,
}

pub const ITEMS: &[RxItem] = &[
    RxItem {
        id: 1,
        name: "Prescription Dispensing",
        category: "Prescription",
        note: "Ethical and generic prescription medicines verified by licensed pharmacists.",
    },
    RxItem {
        id: 2,
        name: "Chronic Care Refills",
        category: "Prescription",
        note: "Diabetes, cardiac, hypertension, and respiratory maintenance refills.",
    },
    RxItem {
        id: 3,
        name: "OTC & Pain / Fever Relief",
        category: "OTC & Wellness",
        note: "Analgesics, antacids, ORS, and everyday seasonal care essentials.",
    },
    RxItem {
        id: 4,
        name: "Vitamins & Immunity",
        category: "OTC & Wellness",
        note: "Multivitamins, calcium, protein, and nutritional supplements.",
    },
    RxItem {
        id: 5,
        name: "BP & Glucometer Supplies",
        category: "Diagnostics & Care",
        note: "Blood glucose test strips, lancets, digital thermometers, and BP monitors.",
    },
    RxItem {
        id: 6,
        name: "First-Aid & Wound Care",
        category: "Diagnostics & Care",
        note: "Sterile gauze, antiseptic solutions, bandages, and surgical dressings.",
    },
];

/// Pharmacy items filtered by category; "All" (or empty) returns everything.
pub fn by_category(category: &str) -> Vec<&'static RxItem> {
    ITEMS
        .iter()
        .filter(|item| {
            category.is_empty()
                || category.eq_ignore_ascii_case("all")
                || item.category.eq_ignore_ascii_case(category)
        })
        .collect()
}

/// Counts unique valid item IDs in a comma-separated list, ignoring invalid/unknown IDs.
pub fn checklist_count(ids_csv: &str) -> usize {
    let mut seen: Vec<u32> = Vec::new();
    for part in ids_csv.split(',') {
        if let Ok(id) = part.trim().parse::<u32>() {
            if ITEMS.iter().any(|item| item.id == id) && !seen.contains(&id) {
                seen.push(id);
            }
        }
    }
    seen.len()
}

fn esc(s: &str) -> String {
    s.replace('\\', "\\\\").replace('"', "\\\"")
}

/// Hand-rolled JSON array of pharmacy items for a category.
pub fn services_json(category: &str) -> String {
    let rows: Vec<String> = by_category(category)
        .iter()
        .map(|item| {
            format!(
                "{{\"id\":{},\"name\":\"{}\",\"category\":\"{}\",\"note\":\"{}\"}}",
                item.id,
                esc(item.name),
                esc(item.category),
                esc(item.note)
            )
        })
        .collect();
    format!("[{}]", rows.join(","))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn all_returns_full_list() {
        assert_eq!(by_category("All").len(), ITEMS.len());
        assert_eq!(by_category("").len(), ITEMS.len());
    }

    #[test]
    fn category_filter_case_insensitive() {
        assert_eq!(by_category("prescription").len(), 2);
        assert_eq!(by_category("OTC & WELLNESS").len(), 2);
        assert_eq!(by_category("diagnostics & care").len(), 2);
        assert!(by_category("unknown").is_empty());
    }

    #[test]
    fn ids_are_unique() {
        for item in ITEMS {
            assert_eq!(ITEMS.iter().filter(|t| t.id == item.id).count(), 1);
        }
    }

    #[test]
    fn checklist_counts_valid_unique_ids() {
        assert_eq!(checklist_count("1,2,2,6"), 3);
        assert_eq!(checklist_count("99,bad,,4"), 1);
        assert_eq!(checklist_count(""), 0);
    }

    #[test]
    fn json_shape() {
        let j = services_json("Diagnostics & Care");
        assert!(j.starts_with('[') && j.ends_with(']'));
        assert!(j.contains("\"name\":\"BP & Glucometer Supplies\""));
        assert_eq!(services_json("none"), "[]");
    }

    #[test]
    fn listing_details_from_maps() {
        assert_eq!(NAME, "RX PHARMACY");
        assert!(ADDRESS.contains("68 IQ City Road") && ADDRESS.contains("713206"));
        assert!(MAPS_URL.starts_with("https://maps.app.goo.gl/"));
    }
}
