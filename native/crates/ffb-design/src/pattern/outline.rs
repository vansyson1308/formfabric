pub type P = [f64; 2];

pub fn far(a: P, b: P) -> f64 {
    (a[0] - b[0]).hypot(a[1] - b[1])
}

pub fn mid(a: P, b: P, t: f64) -> P {
    [a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t]
}

pub fn bezier(p: [P; 4], t: f64) -> P {
    let u = 1.0 - t;
    let k = [u * u * u, 3.0 * u * u * t, 3.0 * u * t * t, t * t * t];
    [0, 1].map(|i| k[0] * p[0][i] + k[1] * p[1][i] + k[2] * p[2][i] + k[3] * p[3][i])
}

pub fn length(line: &[P]) -> f64 {
    line.windows(2).map(|w| far(w[0], w[1])).sum()
}

/// A corner or a curve point; the handles are offsets from the point.
#[derive(Debug, Clone, PartialEq)]
pub struct Node {
    pub p: P,
    pub h_in: Option<P>,
    pub h_out: Option<P>,
    pub smooth: bool,
}

/// A named run of segments round the outline.
#[derive(Debug, Clone, PartialEq)]
pub struct Edge {
    pub name: &'static str,
    pub first: usize,
    pub count: usize,
}

/// A closed outline, anticlockwise with y up.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Outline {
    pub nodes: Vec<Node>,
    pub edges: Vec<Edge>,
}

impl Outline {
    pub fn segment(&self, i: usize) -> [P; 4] {
        let (a, b) = (&self.nodes[i % self.nodes.len()], &self.nodes[(i + 1) % self.nodes.len()]);
        let third = [(b.p[0] - a.p[0]) / 3.0, (b.p[1] - a.p[1]) / 3.0];
        let (o, i) = match (a.h_out, b.h_in) {
            (None, None) => (third, [-third[0], -third[1]]),
            (o, i) => (o.unwrap_or_default(), i.unwrap_or_default()),
        };
        [a.p, [a.p[0] + o[0], a.p[1] + o[1]], [b.p[0] + i[0], b.p[1] + i[1]], b.p]
    }

    pub fn edge(&self, name: &str) -> Option<&Edge> {
        self.edges.iter().find(|e| e.name == name)
    }

    /// The points along an edge, sixteen to a segment; empty when there is no such edge.
    pub fn trace(&self, name: &str) -> Vec<P> {
        let Some(e) = self.edge(name) else { return Vec::new() };
        let mut out = vec![self.nodes[e.first % self.nodes.len()].p];
        for s in e.first..e.first + e.count {
            let b = self.segment(s);
            out.extend((1..=16).map(|k| bezier(b, k as f64 / 16.0)));
        }
        out
    }

    pub fn length(&self, name: &str) -> f64 {
        length(&self.trace(name))
    }

    /// The length of an edge or of one segment of it.
    pub fn length_of(&self, name: &str, segment: Option<usize>) -> f64 {
        let line = self.trace(name);
        segment.map_or_else(|| length(&line), |k| length(&line[(16 * k).min(line.len() - 1)..(16 * k + 17).min(line.len())]))
    }

    /// The whole outline as points, without repeating the first.
    pub fn line(&self) -> Vec<P> {
        (0..self.nodes.len()).flat_map(|s| (0..16).map(move |k| (s, k))).map(|(s, k)| bezier(self.segment(s), f64::from(k) / 16.0)).collect()
    }

    pub fn moved(mut self, by: P) -> Outline {
        self.nodes.iter_mut().for_each(|n| n.p = [n.p[0] + by[0], n.p[1] + by[1]]);
        self
    }

    /// Mirrored left to right, still anticlockwise and starting at the first edge. Edges keep their names.
    pub fn flipped(self) -> Outline {
        let n = self.nodes.len();
        let start = self.edges.first().map_or(0, |e| (2 * n - 1 - e.first - e.count) % n);
        let turn = |h: Option<P>| h.map(|h| [-h[0], h[1]]);
        let mut nodes: Vec<Node> = self.nodes.into_iter().rev().map(|q| Node { p: [-q.p[0], q.p[1]], h_in: turn(q.h_out), h_out: turn(q.h_in), smooth: q.smooth }).collect();
        nodes.rotate_left(start);
        let mut edges: Vec<Edge> = self.edges.into_iter().map(|e| Edge { first: (3 * n - 1 - e.first - e.count - start) % n, ..e }).collect();
        edges.sort_by_key(|e| e.first);
        Outline { nodes, edges }
    }
}

/// Draws an outline edge by edge; the edge that comes back to the start closes it.
pub struct Pen(Outline);

impl Pen {
    pub fn at(p: P) -> Pen {
        Pen(Outline { nodes: vec![Node { p, h_in: None, h_out: None, smooth: false }], edges: Vec::new() })
    }

    fn put(&mut self, p: P, h_in: Option<P>, smooth: bool) {
        if far(p, self.0.nodes[0].p) < 1e-6 && self.0.nodes.len() > 2 {
            self.0.nodes[0].h_in = h_in;
        } else {
            self.0.nodes.push(Node { p, h_in, h_out: None, smooth });
        }
    }

    fn here(&self) -> P {
        self.0.nodes[self.0.nodes.len() - 1].p
    }

    pub fn line(mut self, name: &'static str, p: P) -> Pen {
        let first = self.0.nodes.len() - 1;
        self.put(p, None, false);
        self.0.edges.push(Edge { name, first, count: 1 });
        self
    }

    /// One edge of straight pieces.
    pub fn corners(mut self, name: &'static str, points: &[P]) -> Pen {
        let first = self.0.nodes.len() - 1;
        points.iter().for_each(|p| self.put(*p, None, false));
        self.0.edges.push(Edge { name, first, count: points.len() });
        self
    }

    /// One edge of Bezier pieces: for each its two control points and its end. The joints inside are smooth.
    pub fn curves(mut self, name: &'static str, parts: &[[P; 3]]) -> Pen {
        let first = self.0.nodes.len() - 1;
        for (i, [a, b, p]) in parts.iter().enumerate() {
            let from = self.here();
            let last = self.0.nodes.len() - 1;
            self.0.nodes[last].h_out = Some([a[0] - from[0], a[1] - from[1]]);
            self.put(*p, Some([b[0] - p[0], b[1] - p[1]]), i + 1 < parts.len());
        }
        self.0.edges.push(Edge { name, first, count: parts.len() });
        self
    }

    /// One smooth edge through points, the first being where the pen is.
    pub fn through(self, name: &'static str, points: &[P]) -> Pen {
        if points.len() == 1 {
            return self.line(name, points[0]);
        }
        let mut all = vec![self.here()];
        all.extend_from_slice(points);
        let last = all.len() - 1;
        let lean = |i: usize| -> P {
            let slope = |a: P, b: P| { let l = far(a, b).max(1e-9); [(b[0] - a[0]) / l, (b[1] - a[1]) / l] };
            if i == 0 || i == last {
                let (a, b) = if i == 0 { (all[0], all[1]) } else { (all[last - 1], all[last]) };
                return slope(a, b);
            }
            let (l0, l1) = (far(all[i - 1], all[i]), far(all[i], all[i + 1]));
            let (s0, s1) = (slope(all[i - 1], all[i]), slope(all[i], all[i + 1]));
            let k = l1 / (l0 + l1).max(1e-9);
            slope([0.0; 2], [s0[0] * k + s1[0] * (1.0 - k), s0[1] * k + s1[1] * (1.0 - k)])
        };
        let parts: Vec<[P; 3]> = (0..last)
            .map(|i| {
                let (a, b, l) = (all[i], all[i + 1], far(all[i], all[i + 1]) / 3.0);
                let (s, e) = (lean(i), lean(i + 1));
                [[a[0] + s[0] * l, a[1] + s[1] * l], [b[0] - e[0] * l, b[1] - e[1] * l], b]
            })
            .collect();
        self.curves(name, &parts)
    }

    pub fn done(self) -> Outline {
        self.0
    }
}
