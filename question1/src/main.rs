pub struct L {
    x: usize,
    y: usize,
}

/// This program takes in 2 parameters, a text and a string (both string references)
/// It will then return a vector of L, where each L contains an x and a y
/// The vector is constructed by iteratoring over each line in text, then if there
/// are any instances of the given string it will append their starting index onto the vector
/// Thus, the final vector being returned contains the line numbers with the given string and the index it appears in that line
///
/// Output:
/// x : 0, y : 16
/// x : 2, y : 21
/// x : 4, y : 18
/// x : 12, y : 23
/// x : 13, y : 42
///
pub fn foo(text: &str, string: &str) -> Vec<L> {
    let mut r = Vec::new();
    let mut x = 0;
    for line in text.lines() {
        for (y, _) in line.match_indices(string) {
            r.push(L { x: x, y: y })
        }
        x += 1;
    }
    r
}

pub fn main() {
    let results = foo(
        "Shall I compare thee to a summer's day?
Thou art more lovely and more temperate:
Rough winds do shake the darling buds of May,
And summer's lease hath all too short a date:
Sometimes too hot the eye of heaven shines,
And too often is his gold complexion dimm'd:
And every fair from fair sometimes declines,
By chance or natures changing course untrimm'd;
By thy eternal summer shall not fade,
Nor lose possession of that fair thou owest;
Nor shall Death brag thou wander'st in his shade,
When in eternal lines to time thou growest:
So long as men can breathe or eyes can see,
So long lives this and this gives life to thee.",
        "the",
    );
    for x in results {
        println!("x : {}, y : {}", x.x, x.y);
    }
}
