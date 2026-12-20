use super::DaySolver;

pub struct Day05Solver;

type PageOrder = Vec<i32>;
struct PageRule {
    left: i32,
    right: i32,
}

impl DaySolver for Day05Solver {
    fn day_number(&self) -> i32 {
        5
    }
    fn part_one(&self, contents: &str) -> String {
        let (rules, orders) = parse_contents(contents);
        let mut is_wrong: bool;
        let mut counter = 0;

        for order in orders {
            let mut used: Vec<i32> = Vec::new();
            is_wrong = false;

            for page in &order {
                let must_be_before: Vec<i32> = rules
                    .iter()
                    .filter(|x| x.right == *page)
                    .map(|x| x.left)
                    .filter(|x| order.contains(x))
                    .collect();

                if !must_be_before.iter().all(|x| used.contains(x)) {
                    is_wrong = true;
                }
                used.push(*page);
            }
            if !is_wrong {
                let middle = (order.len() - 1) / 2;
                counter += order[middle];
            }
        }
        counter.to_string()
    }

    fn part_two(&self, contents: &str) -> String {
        "hello".to_string()
    }
}

fn parse_contents(contents: &str) -> (Vec<PageRule>, Vec<PageOrder>) {
    let (rules, orders) = contents.split_once("\n\n").unwrap();

    let rules_parsed: Vec<PageRule> = rules
        .lines()
        .map(|x| {
            let parts: Vec<i32> = x.split("|").map(|x| x.parse::<i32>().unwrap()).collect();
            PageRule {
                left: parts[0],
                right: parts[1],
            }
        })
        .collect();

    let orders_parsed: Vec<PageOrder> = orders
        .lines()
        .map(|x| {
            x.split(',')
                .map(|i| i.parse::<i32>().unwrap())
                .collect::<PageOrder>()
        })
        .collect();

    (rules_parsed, orders_parsed)
}
