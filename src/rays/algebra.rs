use super::types::*;

pub struct LineVector {
    m_x: f64,
    m_y: f64,
    c: f64,
}

impl LineVector {
    pub fn from_points(a: &Point, b: &Point) -> Self {
        let m_x = b.x.into_inner() - a.x.into_inner();
        let m_y = b.y.into_inner() - a.y.into_inner();
        let c = if m_x == 0.0 {
            0.0
        } else {
            let f = a.x.into_inner() / m_x;
            a.y.into_inner() - f * m_y
        };
        LineVector { m_x, m_y, c }
    }

    pub fn from_line(line: &Line) -> Self {
        LineVector::from_points(&line.a, &line.b)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn create_and_test_vec(
        ax: f64,
        ay: f64,
        bx: f64,
        by: f64,
        exp_mx: f64,
        exp_my: f64,
        exp_c: f64,
    ) {
        let v1 = LineVector::from_points(&Point::new(ax, ay), &Point::new(bx, by));
        assert_eq!(v1.m_x, exp_mx);
        assert_eq!(v1.m_y, exp_my);
        assert_eq!(v1.c, exp_c);
    }

    #[test]
    fn test_vector_creation() {
        create_and_test_vec(1.0, 1.0, 2.0, 2.0, 1.0, 1.0, 0.0);
        create_and_test_vec(1.0, 1.0, 2.0, 0.0, 1.0, -1.0, 2.0);
        create_and_test_vec(1.0, 2.0, 2.0, 3.0, 1.0, 1.0, 1.0);
        create_and_test_vec(1.0, 1.0, 3.0, 2.0, 2.0, 1.0, 0.5);
        create_and_test_vec(1.0, 1.0, 1.0, 1.0, 0.0, 0.0, 0.0);
        create_and_test_vec(1.0, 1.0, 2.0, 1.0, 1.0, 0.0, 1.0);
        create_and_test_vec(1.0, 1.0, 1.0, 2.0, 0.0, 1.0, 0.0);
    }
}
