use crate::geo::{divide, Xy};

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ComparisonSettings {
    pub route_group_m: f64,
    pub route_points: usize,
    pub reference_share: f64,
}

impl Default for ComparisonSettings {
    fn default() -> Self {
        ComparisonSettings { route_group_m: 30.0, route_points: 20, reference_share: 1.0 / 3.0 }
    }
}

/// 同じ区間（legKey）を走った 1 人ぶん
#[derive(Clone, Debug, PartialEq)]
pub struct LegEntry {
    pub run: usize,
    pub leg: usize,
    pub time_s: f64,
    pub path: Vec<Xy>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct RouteGroup {
    pub members: Vec<usize>,
    pub best_s: f64,
    pub mean_s: f64,
}

#[derive(Clone, Debug, PartialEq)]
pub struct LegComparison {
    pub ranks: Vec<usize>,
    pub best: usize,
    pub reference_s: f64,
    pub groups: Vec<RouteGroup>,
    pub group_of: Vec<usize>,
}

/// 区間の基準は、速い方から reference_share の人の区間タイムの中央値
pub fn compare(entries: &[LegEntry], settings: &ComparisonSettings) -> Option<LegComparison> {
    if entries.is_empty() {
        return None;
    }
    let mut order: Vec<usize> = (0..entries.len()).collect();
    order.sort_by(|a, b| entries[*a].time_s.total_cmp(&entries[*b].time_s));
    let mut ranks = vec![0; entries.len()];
    for (position, &entry) in order.iter().enumerate() {
        let tied = position > 0 && entries[order[position - 1]].time_s == entries[entry].time_s;
        ranks[entry] = if tied { ranks[order[position - 1]] } else { position + 1 };
    }
    let fastest = ((entries.len() as f64 * settings.reference_share).ceil() as usize).clamp(1, entries.len());
    let reference_s = median(&order[..fastest].iter().map(|i| entries[*i].time_s).collect::<Vec<_>>());

    let (groups, group_of) = route_groups(entries, settings);
    Some(LegComparison { ranks, best: order[0], reference_s, groups, group_of })
}

/// 道すじを同じ数の点にそろえ、点ごとの距離の平均が route_group_m 以下の組をつないでまとめる。
/// まとまりは最速の人の速い順に並べる
fn route_groups(entries: &[LegEntry], settings: &ComparisonSettings) -> (Vec<RouteGroup>, Vec<usize>) {
    let shapes: Vec<Vec<Xy>> = entries.iter().map(|e| divide(&e.path, settings.route_points)).collect();
    let mut parent: Vec<usize> = (0..entries.len()).collect();
    fn root(parent: &mut [usize], mut i: usize) -> usize {
        while parent[i] != i {
            parent[i] = parent[parent[i]];
            i = parent[i];
        }
        i
    }
    for a in 0..entries.len() {
        for b in a + 1..entries.len() {
            let mean = shapes[a].iter().zip(&shapes[b]).map(|(p, q)| p.distance(*q)).sum::<f64>() / shapes[a].len() as f64;
            if mean <= settings.route_group_m {
                let (ra, rb) = (root(&mut parent, a), root(&mut parent, b));
                parent[ra] = rb;
            }
        }
    }
    let mut groups: Vec<(usize, Vec<usize>)> = Vec::new();
    for entry in 0..entries.len() {
        let r = root(&mut parent, entry);
        match groups.iter_mut().find(|(id, _)| *id == r) {
            Some((_, members)) => members.push(entry),
            None => groups.push((r, vec![entry])),
        }
    }
    let mut groups: Vec<RouteGroup> = groups
        .into_iter()
        .map(|(_, members)| {
            let times: Vec<f64> = members.iter().map(|m| entries[*m].time_s).collect();
            RouteGroup {
                best_s: times.iter().copied().fold(f64::INFINITY, f64::min),
                mean_s: times.iter().sum::<f64>() / times.len() as f64,
                members,
            }
        })
        .collect();
    groups.sort_by(|a, b| a.best_s.total_cmp(&b.best_s));
    let mut group_of = vec![0; entries.len()];
    for (index, group) in groups.iter().enumerate() {
        for member in &group.members {
            group_of[*member] = index;
        }
    }
    (groups, group_of)
}

pub fn median(values: &[f64]) -> f64 {
    let mut sorted = values.to_vec();
    sorted.sort_by(f64::total_cmp);
    let middle = sorted.len() / 2;
    if sorted.len().is_multiple_of(2) {
        (sorted[middle - 1] + sorted[middle]) / 2.0
    } else {
        sorted[middle]
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn entry(run: usize, time_s: f64, via: Xy) -> LegEntry {
        LegEntry { run, leg: 0, time_s, path: vec![Xy::new(0.0, 0.0), via, Xy::new(0.0, 400.0)] }
    }

    #[test]
    fn runners_on_the_same_side_share_a_route_group() {
        let entries = [
            entry(0, 200.0, Xy::new(100.0, 200.0)),
            entry(1, 180.0, Xy::new(-100.0, 200.0)),
            entry(2, 230.0, Xy::new(110.0, 200.0)),
            entry(3, 260.0, Xy::new(-95.0, 200.0)),
        ];
        let comparison = compare(&entries, &ComparisonSettings::default()).unwrap();
        assert_eq!(comparison.ranks, vec![2, 1, 3, 4]);
        assert_eq!(comparison.group_of, vec![1, 0, 1, 0]);
        assert_eq!(comparison.groups[0].best_s, 180.0);
        assert_eq!(comparison.groups[1].mean_s, 215.0);
        assert_eq!(comparison.reference_s, 190.0);
    }
}
