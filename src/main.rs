use proconio::input;

#[derive(Clone)]
struct Input {
    n: usize,
    h: Vec<usize>,
    c: Vec<usize>,
    a: Vec<Vec<usize>>,
}

impl Input {
    fn parse() -> Self {
        input! {
            n: usize,
            h: [usize; n],
            c: [usize; n],
            a: [[usize; n]; n],
        }
        
        Self { n, h, c, a }
    }
}

struct Solver {
    input: Input,
    ans: Vec<(isize, isize)>,
    turn: usize,
}

impl Solver {
    fn new(input: &Input) -> Self {
        let input = input.clone();
        let ans = Vec::new();
        let turn = 0;

        Self { input, ans, turn }
    }

    fn action(&self, weapon: &mut Vec<usize>, treasure: &mut Vec<usize>, a: &Vec<Vec<usize>>) -> (isize, isize) {
        let n = self.input.n;
        let mut w = -1;
        let mut b = -1;
        let mut hp = usize::MAX;
        for j in 0..n {
            if treasure[j] > 0 && hp > treasure[j] {
                b = j as isize;
                hp = treasure[j];
            }
        }
        let mut damage = 1;
        for i in 0..n {
            if weapon[i] == 0 { continue; }
            for j in 0..n {
                if treasure[j] == 0 { continue; }
                if damage < a[i][j] {
                    damage = a[i][j];
                    w = i as isize;
                    b = j as isize;
                }
            }
        }
        assert!(b >= 0, "b < 0?");

        (w, b)
    }

    fn atack(&self, w: isize, b: isize, weapon: &mut Vec<usize>, treasure: &mut Vec<usize>, a: &Vec<Vec<usize>>) -> bool {
        let mut ret = false;
        let b = b as usize;
        let damage = if w == -1 { 1 } else { a[w as usize][b] };
        if treasure[b] > damage {
            treasure[b] -= damage;
        } else {
            treasure[b] = 0;
            weapon[b] = self.input.c[b];
            ret = true;
        }
        if w >= 0 {
            weapon[w as usize] -= 1;
        }

        ret
    }

    fn solve(&mut self) {
        let n = self.input.n;
        let mut treasure: Vec<usize> = self.input.h.clone();
        let mut weapon: Vec<usize> = vec![0; n];
        let a = self.input.a.clone();
        let mut turn = 0;
        let mut left = n;
        let mut ans: Vec<(isize, isize)> = Vec::new();
        
        loop {
            turn += 1;
            let (w, b) = self.action(&mut weapon, &mut treasure, &a);
            ans.push((w, b));
            if self.atack(w, b, &mut weapon, &mut treasure, &a) { left -= 1; }
            if left == 0 { break; }
        }
        self.turn = turn;
        self.ans = ans;
    }

    fn result(&self) {
        let score = self.input.h.iter().sum::<usize>() - self.turn + 1;
        eprintln!("{{ \"n\": {}, \"score\": {} }}", self.input.n, score);
    }

    fn ans(&self) {
        for &(w, b) in self.ans.iter() {
            println!("{} {}", w, b);
        }
    }
}

fn main() {
    let input = Input::parse();
    let mut solver = Solver::new(&input);
    solver.solve();
    solver.result();
    solver.ans();
}
