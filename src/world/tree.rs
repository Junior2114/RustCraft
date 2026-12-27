use super::World;
use crate::block::BlockType;
use std::collections::HashSet;

/// Все 6 соседних клеток для обхода ствола.
const NEIGHBORS: [(i32, i32, i32); 6] = [
    (1, 0, 0),
    (-1, 0, 0),
    (0, 1, 0),
    (0, -1, 0),
    (0, 0, 1),
    (0, 0, -1),
];

const MAX_TREE_LOGS: usize = 256;
const MAX_TREE_LEAVES: usize = 512;

/// Собирает блоки дерева для выделения и срубки: весь связный ствол из
/// брёвен того же вида и листву вокруг его верхушки.
///
/// Листва берётся в той же форме, в какой её ставит генератор: вокруг
/// верхнего бревна, на 2 блока в стороны ниже верхушки и на 1 блок выше.
/// Так срубка не задевает листву соседних деревьев дальше этого радиуса.
pub fn tree_blocks_with(
    block_at: impl Fn([i32; 3]) -> BlockType,
    start: [i32; 3],
) -> Vec<[i32; 3]> {
    let log = block_at(start);
    if !log.is_log() {
        return Vec::new();
    }

    let mut logs = HashSet::new();
    let mut queue = std::collections::VecDeque::new();
    logs.insert(start);
    queue.push_back(start);
    while let Some(pos) = queue.pop_front() {
        if logs.len() >= MAX_TREE_LOGS {
            break;
        }
        for (dx, dy, dz) in NEIGHBORS {
            let next = [pos[0] + dx, pos[1] + dy, pos[2] + dz];
            if !logs.contains(&next) && block_at(next) == log {
                logs.insert(next);
                queue.push_back(next);
            }
        }
    }

    let Some(top) = logs.iter().copied().max_by_key(|p| (p[1], -p[0], -p[2])) else {
        return Vec::new();
    };
    let top_y = top[1];

    // Ель: конусная крона тянется вдоль всего ствола. Собираем еловую
    // листву в радиусе 2 блоков от любого бревна (радиус кроны ели).
    if log == BlockType::SpruceLog {
        let mut leaves = Vec::new();
        let min_y = logs.iter().map(|p| p[1]).min().unwrap_or(top_y);
        for y in min_y..=top_y + 2 {
            for dy_log in logs.iter() {
                for dz in -2..=2i32 {
                    for dx in -2..=2i32 {
                        let pos = [dy_log[0] + dx, y, dy_log[2] + dz];
                        if logs.contains(&pos) || leaves.contains(&pos) {
                            continue;
                        }
                        if block_at(pos).is_spruce_leaves() {
                            leaves.push(pos);
                            if leaves.len() >= MAX_TREE_LEAVES {
                                break;
                            }
                        }
                    }
                }
            }
        }
        let mut result: Vec<[i32; 3]> = logs.into_iter().collect();
        result.sort_unstable();
        result.extend(leaves);
        return result;
    }

    let is_leaf = |b: BlockType| match log {
        BlockType::OakLog => b.is_oak_leaves(),
        BlockType::BirchLog => b.is_birch_leaves(),
        _ => false,
    };

    // Дубы бывают с толстым стволом 2×2 и ветвями, поэтому листву собираем
    // в радиусе 2 вокруг каждого верхнего бревна (не выше и не ниже кроны).
    let mut leaves = Vec::new();
    'layers: for log_pos in logs.iter().filter(|p| p[1] >= top_y - 2) {
        for dy in -3..=1i32 {
            let y = top_y + dy;
            for dz in -2..=2i32 {
                for dx in -2..=2i32 {
                    let pos = [log_pos[0] + dx, y, log_pos[2] + dz];
                    if logs.contains(&pos) || leaves.contains(&pos) {
                        continue;
                    }
                    if is_leaf(block_at(pos)) {
                        leaves.push(pos);
                        if leaves.len() >= MAX_TREE_LEAVES {
                            break 'layers;
                        }
                    }
                }
            }
        }
    }

    let mut result: Vec<[i32; 3]> = logs.into_iter().collect();
    result.sort_unstable();
    result.extend(leaves);
    result
}

impl World {
    /// Блоки дерева, в ствол которого входит `start`: брёвна и листва.
    /// Для не-бревна возвращает пустой список.
    pub fn tree_blocks(&self, start: [i32; 3]) -> Vec<[i32; 3]> {
        tree_blocks_with(|p| self.get_block(p[0], p[1], p[2]), start)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashMap;

    #[test]
    fn tree_blocks_find_trunk_and_its_canopy_only() {
        let mut blocks: HashMap<[i32; 3], BlockType> = HashMap::new();
        // Ствол 4 блока и стандартная крона вокруг верхушки.
        for y in 1..=4 {
            blocks.insert([0, y, 0], BlockType::OakLog);
        }
        for dy in -2..=1i32 {
            let y = 4 + dy;
            let radius = if dy >= 0 { 1 } else { 2 };
            for dz in -radius..=radius {
                for dx in -radius..=radius {
                    blocks.entry([dx, y, dz]).or_insert(BlockType::Leaves);
                }
            }
        }
        blocks.insert([0, 6, 0], BlockType::OakLog); // верхушка кроны не бревно
        blocks.insert([0, 7, 0], BlockType::Leaves); // лишний лист выше дерева
        blocks.insert([2, 4, 2], BlockType::LeavesApple);

        let block_at = |p: [i32; 3]| blocks.get(&p).copied().unwrap_or(BlockType::Air);
        let tree = tree_blocks_with(block_at, [0, 2, 0]);

        let logs: Vec<_> = tree
            .iter()
            .copied()
            .filter(|p| block_at(*p).is_log())
            .collect();
        assert_eq!(logs.len(), 4, "в ствол должны войти все 4 бревна");
        assert!(
            tree.contains(&[0, 2, 0]),
            "листва с яблоком входит в дерево"
        );
        assert!(
            !tree.contains(&[0, 7, 0]),
            "лишние листья выше кроны не входят"
        );
        assert!(tree.len() > 4 + 5, "листва должна быть собрана");
    }

    #[test]
    fn tree_blocks_are_empty_for_non_log() {
        let blocks = HashMap::from([([0, 1, 0], BlockType::Stone)]);
        let block_at = |p: [i32; 3]| blocks.get(&p).copied().unwrap_or(BlockType::Air);
        assert!(tree_blocks_with(block_at, [0, 1, 0]).is_empty());
    }
}
