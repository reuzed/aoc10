use std::fs;

#[derive(Debug)]
struct Problem{
    indicator: Vec<bool>,
    schematics: Vec<Vec<usize>>,
    joltage_req: Vec<usize>
}

fn read_line(line: &String) -> Problem {
    let indicator = {
        let indicator_part = line.split(']').next().unwrap().split('[').nth(1).unwrap();
        indicator_part.chars().map(|c| match c {
            '.' => false,
            _ => true
        }).collect()
    };
    let joltage_req = {
        let joltage_req_part = line.split('{').nth(1).unwrap().split('}').nth(0).unwrap();
        joltage_req_part.split(',').map(|s| usize::from_str_radix(s, 10).unwrap()).collect()
    };
    let schematics = {
        let schematics_part = line.split(']').nth(1).unwrap().split('{').nth(0).unwrap();
        schematics_part.split(')').filter(|s| s.trim().len()>1).map(|s| &s.trim()[1..]).map(
            |l| l.split(',').map(|s| usize::from_str_radix(s, 10).unwrap()).collect::<Vec<usize>>()
        ).collect()
    };
    return Problem { indicator: indicator, schematics: schematics, joltage_req: joltage_req }
}

fn read_input(filename: String) -> Vec<Problem> {
    let contents = fs::read_to_string(filename).expect("File exists");
    let lines: Vec<String> = contents.trim().split("\n").map(|s| s.to_string()).collect();
    return lines.iter().map(read_line).collect()

}

fn range_powerset(n: usize) -> Vec<Vec<usize>> {
    // Return an iterator over sets of indices representing the power set of [0..n]
    let mut subsets:  Vec<Vec<usize>> = Vec::new();
    for bin in 0..2_usize.pow(n.try_into().unwrap()) {
        let mut subset: Vec<usize> = Vec::new();
        for k in 0..n {
            if bin / 2_usize.pow(k.try_into().unwrap()) % 2 == 1 {
                subset.push(k);
            }
        }
        subsets.push(subset);
    }
    subsets.sort_by(|a,b| a.len().cmp(&b.len()));
    return subsets
}
fn main() {
    let filename = "example.txt".to_string();
    // let filename = "input.txt".to_string();
    let problems = read_input(filename);
    // for problem in problems.iter(){
    //     println!("Indicator lights: {} Buttons: {}", problem.indicator.len(), problem.schematics.len())
    // }
    // println!("{:?}", problems[0]);

    println!("{:?}", range_powerset(4));
}
