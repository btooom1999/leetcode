use std::collections::HashMap;

fn most_popular_creator(creators: Vec<String>, ids: Vec<String>, views: Vec<i32>) -> Vec<Vec<String>> {
    let mut hashmap = HashMap::<&'static str, (i64, i32, &'static str)>::new();
    let n = creators.len();

    let mut max = 0;
    for i in 0..n {
        let val = hashmap.entry(&creators[i]).or_default();
        if val.1 < views[i] || (val.1 == views[i] && (val.2.is_empty() || val.2 > &ids[i])) {
            val.2 = &ids[i];
        }

        val.1 = val.1.max(views[i]);
        val.0 += views[i] as i64;
        max = max.max(val.0);
    }

    let mut res = vec![];
    for (name, (total_views, _, id,)) in hashmap {
        if total_views == max {
            res.push(vec![name.to_string(), id.to_string()]);
        }
    }

    res
}

pub fn main() {
    let creators = ["alice","bob","alice","chris"].into_iter().map(String::from).collect();
    let ids = ["one","two","three","four"].into_iter().map(String::from).collect();
    let views = [5,10,5,4].to_vec();
    println!("{:?}", most_popular_creator(creators, ids, views));
}
