use crate::day::{Day, Answer};
use std::{collections::HashMap, mem};

struct ConnList {
    from: usize,
    to: Vec<usize>,
}

impl ConnList {
    // Read one line of the format AAA-BB,CCC,...
    // Where AAA is an integer, the from value, and BB and CCC are the to values
    fn from_str(text: &str) -> ConnList {
        let components: Vec<&str> = text.split("-").collect();
        let from = components[0].parse::<usize>().unwrap();

        let to = components[1]
            .split(",")
            .map(|s| {
                s.parse::<usize>().unwrap()
            })
            .collect();

        ConnList { from, to }
    }
}

// A representation of the puzzle inputs.
struct Input {
    lists: Vec<ConnList>,
}

impl Input {
    fn read(text: &str) -> Input 
    {
        let mut lists = Vec::new();
        for line in text.lines() {
            // Process a line
            let list = ConnList::from_str(line);
            lists.push(list);
        }

        Input { lists }
    }
}

struct Orientation {
    swap_xy: bool,
    scale_x: isize,
    scale_y: isize,
    offset_x: isize,
    offset_y: isize,
}

/*
impl Orientation {
    fn raw_to_target(&self, raw: (usize, usize)) -> (usize, usize) {
        let (raw_x, raw_y) =  if !self.swap_xy {
            (raw.0 as isize, raw.1 as isize)
        }
        else {
            (raw.1 as isize, raw.0 as isize)
        };

        ((raw_x * self.scale_x + self.offset_x) as usize,
         (raw_y * self.scale_y + self.offset_y) as usize
        )
    }

    fn target_to_raw(&self, target: (usize, usize)) -> (usize, usize) {
        let mut raw_x = ((target.0 as isize) - self.offset_x) / self.scale_x;
        let mut raw_y = ((target.1 as isize) - self.offset_y) / self.scale_y;

        if !self.swap_xy {
            (raw_x as usize, raw_y as usize)
        }
        else {
            (raw_y as usize, raw_x as usize)
        }
    }
}
*/

struct Grid {
    connectivity: HashMap<usize, Vec<usize>>,
    raw_coords: Option<HashMap<usize, (usize, usize)>>,
    coord_to_node: Option<HashMap<(usize, usize), usize>>,
    orientation: Option<Orientation>,
}

impl Grid {
    // Create the grid by computing the full connectivity from input.
    fn new(input: &Input) -> Grid {
        // map out full connectivity
        let mut connectivity = HashMap::new();

        for list in &input.lists {
            let from = list.from;
            for to in &list.to {
                let fwd_vec = connectivity.entry(from).or_insert(Vec::new());
                fwd_vec.push(*to);

                let rev_vec= connectivity.entry(*to).or_insert(Vec::new());
                rev_vec.push(from);
            }
        }

        // find a corner

        let mut grid = Grid { connectivity, raw_coords: None, coord_to_node: None, orientation: None };

        grid.set_coords();

        grid
    }

    // Assign coordinates to all nodes.
    // These have arbitrary orientation and will need to be corrected for part 2
    fn set_coords(&mut self) {
        // Create map of node id to (x, y)
        let mut coords = HashMap::new();
        let mut coord_to_node = HashMap::new();

        // Pick a corner and call that (0, 0)
        let corner = self.find_corners()[0];
        coords.insert(corner, (0, 0));
        coord_to_node.insert((0, 0), corner);

        // Walk the x edge from this corner and assign coordinates (x, 0) or (0, y)
        let (x_edge, y_edge) = self.find_edges(corner);
        let mut base = Vec::new();
        for (n, node) in x_edge.iter().enumerate() {
            if !coords.contains_key(node) {
                coords.insert(*node, (n, 0));
                coord_to_node.insert((n, 0), *node);
            }
            base.push(*node);
        }

        for y in 1..y_edge.len() {
            for x in 0..x_edge.len() {
                // find the unassigned neighbor of base[x], that becomes (x, y)
                // then base[x] gets that node id for the next iteration.
                let mut candidate = None;
                for node in &self.connectivity[&base[x]] {
                    if !coords.contains_key(node) {
                        candidate = Some(*node);
                        break;
                    }
                }

                match candidate {
                    Some(node) => {
                        // do stuff
                        coords.insert(node, (x, y));
                        coord_to_node.insert((x, y), node);
                        base[x] = node;
                    }
                    None => {
                        // this should not have happened
                        panic!("No candidate node found!");
                    }
                }
            }
        }

        self.raw_coords = Some(coords);
        self.coord_to_node = Some(coord_to_node);

    }

    // Find the four nodes with only two other nodes connected.  Those are the corners
    fn find_corners(&self) -> Vec<usize> {
        let corners = self.connectivity.iter()
            .filter(|(_k, v)| {
                v.len() == 2
            })
            .map(|(k, _v)| {
                *k
            })
            .collect();

        corners
    }

    fn follow_edge(&self, corner: usize, first: usize) -> Vec<usize> {
        let mut edge = Vec::new();

        // Push the first two nodes we already know into the edge Vec
        edge.push(corner);
        edge.push(first);

        let mut last = corner;
        let mut current = first;

        // While not in the corner, add new edge or corner nodes (ones with three or 2 connections) that
        // that are also edge nodes not equal to last
        while self.connectivity[&current].len() == 3 {
            for next in &self.connectivity[&current] {
                if (*next != last) && (self.connectivity[&next].len() < 4) {
                    // Move to next
                    edge.push(*next);
                    last = current;
                    current = *next;
                    break;
                }
            }
        }

        edge
    }

    fn find_edges(&self, corner: usize) -> (Vec<usize>, Vec<usize>) {
        let edge1 = self.follow_edge(corner, self.connectivity[&corner][0]);
        let edge2 = self.follow_edge(corner, self.connectivity[&corner][1]);

        (edge1, edge2)
    }

    // TODO-DW : Clean up by changing find_center to simply use self.coord_to_node
    // Constructor will need to change to compute x_dim, y_dim.  find_corner(), 
    // follow_edge will have to be used inside constructor so change to utility 
    // methods instead of member functions.

    fn find_center(&self) -> usize {
        // Find a corner
        let corner = self.find_corners()[0];

        // Find the two edges from that corner
        let (edge1, edge2) = self.find_edges(corner);

        // find middles of each edge
        let mid1_index = edge1.len()/2;
        let mid1 = edge1[mid1_index];

        // From midpoint of one edge, explore in perpendicular direction for
        // a distance of half the other edge.
        // To move perpendicularly, will adopt as "wings" the two edge nodes connected
        // to the midpoint.  Then we move from current to next by:
        //    - not going back to last
        //    - not going to a node connected to a wing
        // The new wings should be the nodes connected to next and a wing.

        // Take the first step toward the center from the middle of edge 1
        // That first step toward center is to the node with 4 neighbors.
        let mut last = mid1;
        let mut current: usize = 0;
        for neighbor in &self.connectivity[&mid1] {
            if self.connectivity[neighbor].len() == 4 {
                current = *neighbor;
                break;
            }
        }
        let mut lwing = edge1[mid1_index-1];
        let mut rwing = edge1[mid1_index+1];
        let mut distance = 1;

        while distance < edge2.len()/2 {
            // Classify the nodes around current, updating lwing, rwing, current
            let mut next_lwing = 0;
            let mut next_rwing = 0;
            let mut next_current = 0;
            for node in &self.connectivity[&current] {
                if *node == last {
                    // don't go backward
                }
                else if self.connectivity[&lwing].contains(node) {
                    // new lwing found
                    next_lwing = *node;
                }
                else if self.connectivity[&rwing].contains(node) {
                    // new rwing found
                    next_rwing = *node;
                }
                else {
                    // This must be the way forward
                    next_current = *node;
                }
            }
            last = current;
            current = next_current;
            lwing = next_lwing;
            rwing = next_rwing;
            distance += 1;
        }

        // The current node must be the center
        current

    }

    // Set the orientation of the whole grid by specifying (x, y) coordinates for three nodes
    fn set_orientation(&mut self, fixed_points: [(usize, (isize, isize)); 3]) {
        let mut raw_points = Vec::new();
        for (node, (_target_x, _target_y)) in fixed_points.iter() {
            if let Some(raw_coords) = &self.raw_coords {
                let (x, y) = raw_coords[node];
                raw_points.push((x as isize, y as isize));
                // println!("Node {node}, ({x}, {y}) -> ({target_x}, {target_y})");
            }
            else {
                panic!("")
            }
        }

        let mut swap_xy = false;

        // Figure out X and Y scaling factors
        let target_delta_x = fixed_points[1].1.0 - fixed_points[0].1.0;
        let raw_delta_x = raw_points[1].0 - raw_points[0].0;
        let mut target_per_raw_x = target_delta_x / raw_delta_x;

        let target_delta_y = fixed_points[1].1.1 - fixed_points[0].1.1;
        let raw_delta_y = raw_points[1].1 - raw_points[0].1;
        let mut target_per_raw_y = target_delta_y / raw_delta_y;

        // If they came out different, it's because we need to swap x and y
        if target_per_raw_x.abs() != target_per_raw_y.abs() {
            // Swap X and Y
            swap_xy = true;
            target_per_raw_x = target_delta_x / raw_delta_y;
            target_per_raw_y = target_delta_y / raw_delta_x;
        }

        let (offset_x, offset_y) = if !swap_xy {
            (fixed_points[0].1.0 as isize - (raw_points[0].0 as isize) * target_per_raw_x,
             fixed_points[0].1.1 as isize - (raw_points[0].1 as isize) * target_per_raw_y)
        }
        else {
            (fixed_points[0].1.0 as isize - (raw_points[0].1 as isize) * target_per_raw_x,
             fixed_points[0].1.1 as isize - (raw_points[0].0 as isize) * target_per_raw_y)
        };

        // println!("swap_xy: {swap_xy}\n");
        // println!("target_per_raw_x: {target_per_raw_x}, target_per_raw_y: {target_per_raw_y}");
        // println!("offset_x: {offset_x}, offset_y: {offset_y}");

        let orientation = Orientation { 
            swap_xy, 
            scale_x: target_per_raw_x, scale_y: target_per_raw_y,
            offset_x: offset_x, offset_y: offset_y };

        self.orientation = Some(orientation);

    }

    fn get_oriented_coord(&self, node: usize) -> (usize, usize) {
        if let Some(orientation) = &self.orientation {
            if let Some(raw_coords) = &self.raw_coords {
                let (mut raw_x, mut raw_y) = raw_coords[&node];
                if orientation.swap_xy {
                    mem::swap(&mut raw_x, &mut raw_y);
                }

                let target_x = (raw_x as isize) * orientation.scale_x + orientation.offset_x;
                let target_y = (raw_y as isize) * orientation.scale_y + orientation.offset_y;

                (target_x as usize, target_y as usize)
            }
            else {
                panic!("No raw_coords set?");
            }
        }
        else {
            panic!("get_oriented_coord called when we don't have the orientation.");
        }
    }

}

pub struct Day6 {
    target_node: usize,
    fixed_points: [(usize, (isize, isize)); 3],
}

impl Day6 {
    pub const fn new() -> Self {
        let target_node = 2026;
        let fixed_points = 
            [(1, (47,30)), (2, (29,59)), (3, (56,35))];

        Self { target_node, fixed_points }
    }

    #[cfg(test)]
    fn set_target(&mut self, node: usize, fixed_points: [(usize, (isize, isize)); 3]) {
        self.target_node = node;
        self.fixed_points = fixed_points;
    }
}

impl Day for Day6 {

    // Compute Part 1 solution
    fn part1(&self, text: &str) -> Answer {
        let input = Input::read(text);
        let grid = Grid::new(&input);

        Answer::Numeric(grid.find_center())
    }

    fn part2(&self, text: &str) -> Answer {
        let input = Input::read(text);
        let mut grid = Grid::new(&input);

        grid.set_orientation(self.fixed_points);

        let (x, y) = grid.get_oriented_coord(self.target_node);

        Answer::String(format!("{x},{y}"))
    }
}

#[cfg(test)]
mod test {

    use crate::day6::{Day6, Input, Grid};
    use crate::day::{Day, Answer};
    
    const EXAMPLE1: &str = "\
7-8
6-9,8
1-4,6
5-7,6,2
9-2,4
3-1
8-3
";

    #[test]
    // Read part 1 example and confirm inputs
    fn test_read_part1() {
        let input = Input::read(EXAMPLE1);
                
        assert_eq!(input.lists.len(), 7);
        assert_eq!(input.lists[1].from, 6);
        assert_eq!(input.lists[1].to.len(), 2);
        assert!(input.lists[1].to.contains(&9));
        assert!(input.lists[1].to.contains(&8));
    }

    #[test]
    fn test_grid() {
        let input = Input::read(EXAMPLE1);
        let grid = Grid::new(&input);
        assert_eq!(grid.connectivity.len(), 9);                   // grid has 9 elements
        assert_eq!(grid.connectivity.get(&4).unwrap().len(), 2);  // 4 is a corner
        assert_eq!(grid.connectivity.get(&9).unwrap().len(), 3);  // 9 is an edge
        assert_eq!(grid.connectivity.get(&6).unwrap().len(), 4);  // 6 is a central piece
    }

    #[test]
    fn test_find_corners() {
        let input = Input::read(EXAMPLE1);
        let grid = Grid::new(&input);
        let corners = grid.find_corners();

        assert!(corners.contains(&4));
        assert!(corners.contains(&2));
        assert!(corners.contains(&3));
        assert!(corners.contains(&7));
    }

    #[test]
    fn test_find_edges() {
        let input = Input::read(EXAMPLE1);
        let grid = Grid::new(&input);
        let corners = grid.find_corners();

        // println!("Working with corner[0] = {}", corners[0]);
        let (edge1, edge2) = grid.find_edges(corners[0]);
        println!("edge1: {:?}", edge1);
        println!("edge2: {:?}", edge2);

        let all_edges = vec!{
            vec!{4, 9, 2},
            vec!{2, 9, 4},
            vec!{7, 8, 3},
            vec!{3, 8, 7},
            vec!{7, 5, 2},
            vec!{2, 5, 7},
            vec!{4, 1, 3},
            vec!{3, 1, 4},
        };

        assert!(all_edges.contains(&edge1));
        assert!(all_edges.contains(&edge2));
    }

    #[test]
    fn test_center() {
        let input = Input::read(EXAMPLE1);
        let grid = Grid::new(&input);
        let center = grid.find_center();

        assert_eq!(center, 6);
    }

    #[test]
    fn test_set_orientation() {
        let input = Input::read(EXAMPLE1);
        let mut grid = Grid::new(&input);

        grid.set_orientation([(1, (11, 20)), (2, (10, 22)), (3, (12, 20))]);

        assert_eq!(grid.get_oriented_coord(7), (12, 22));
    }

    #[test]
    // Compute part 1 result on example 1 and confirm expected value.
    fn test_part1() {
        // Based on the example in part 1.
        let d: Day6 = Day6::new();
        assert_eq!(d.part1(EXAMPLE1), Answer::Numeric(6));
    }

    #[test]
    // Compute part 2 result on example 2 and confirm expected value.
    fn test_part2() {
        // Based on the example in part 2.
        let mut d: Day6 = Day6::new();
        d.set_target(7, [(1, (11, 20)), (2, (10, 22)), (3, (12, 20))]);

        assert_eq!(d.part2(EXAMPLE1), Answer::String("12,22".into()));
    }
    
}
