use super::description_symbols::{DescriptionColumn, DescriptionSymbol, DescriptionSymbolCatalog};

#[derive(Clone, Debug, PartialEq)]
pub struct DescriptionSymbolGroup {
    pub number: String,
    pub name: String,
    pub short_name: String,
    pub symbols: Vec<DescriptionSymbol>,
}

const GROUP_NAMES: [(&str, &str, &str); 6] = [
    ("1", "地形", "地形"),
    ("2", "岩と石", "岩と石"),
    ("3", "水と湿地", "水"),
    ("4", "植生", "植生"),
    ("5", "人工物", "人工物"),
    ("6", "特殊な地物", "特殊"),
];

impl DescriptionSymbolGroup {
    pub fn id(&self) -> &str {
        &self.number
    }

    pub fn heading(&self) -> String {
        format!("{} {}", self.number, self.name)
    }

    pub fn number_of(symbol: &DescriptionSymbol) -> &str {
        symbol.reference.split('.').next().unwrap_or("")
    }
}

impl DescriptionSymbolCatalog {
    pub fn groups(&self, column: DescriptionColumn, query: &str) -> Vec<DescriptionSymbolGroup> {
        let found = self.search(query, column);
        let mut numbers: Vec<&str> = Vec::new();
        for symbol in &found {
            let number = DescriptionSymbolGroup::number_of(symbol);
            if !numbers.contains(&number) {
                numbers.push(number);
            }
        }
        numbers
            .into_iter()
            .map(|number| {
                let named = GROUP_NAMES.iter().find(|(key, _, _)| *key == number);
                DescriptionSymbolGroup {
                    number: number.to_string(),
                    name: named.map_or(number, |(_, name, _)| name).to_string(),
                    short_name: named.map_or(number, |(_, _, short)| short).to_string(),
                    symbols: found
                        .iter()
                        .filter(|symbol| DescriptionSymbolGroup::number_of(symbol) == number)
                        .map(|symbol| (*symbol).clone())
                        .collect(),
                }
            })
            .collect()
    }

    pub fn is_grouped(&self, column: DescriptionColumn) -> bool {
        let mut numbers: Vec<&str> = self.symbols_in(column).into_iter().map(DescriptionSymbolGroup::number_of).collect();
        numbers.sort_unstable();
        numbers.dedup();
        numbers.len() > 1
    }
}
