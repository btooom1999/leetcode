use std::{cmp::Reverse, collections::{BTreeSet, HashMap}};

struct FoodRatings {
    hashmap: HashMap<String, (i32, String)>,
    cuisines: HashMap<String, BTreeSet<(i32, Reverse<String>)>>
}

impl FoodRatings {
    fn new(foods: Vec<String>, cuisines: Vec<String>, ratings: Vec<i32>) -> Self {
        let n = foods.len();
        let mut res = Self { hashmap: HashMap::new(), cuisines: HashMap::new() };
        for i in 0..n {
            res.hashmap.insert(foods[i].clone(), (ratings[i], cuisines[i].clone()));
            res.cuisines.entry(cuisines[i].clone()).or_default().insert((ratings[i], Reverse(foods[i].clone())));
        }

        res
    }

    fn change_rating(&mut self, food: String, new_rating: i32) {
        let (old_rating, cuisine) = self.hashmap.get_mut(&food).unwrap();
        let btreeset = self.cuisines.get_mut(cuisine).unwrap();
        btreeset.remove(&(*old_rating, Reverse(food.clone())));
        btreeset.insert((new_rating, Reverse(food.clone())));
        *old_rating = new_rating;
    }

    fn highest_rated(&self, cuisine: String) -> String {
        let btreeset = self.cuisines.get(&cuisine).unwrap();
        btreeset.last().unwrap().1.0.clone()
    }
}

pub fn main() {}
