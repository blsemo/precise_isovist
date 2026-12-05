use crate::Point;
use crate::isovists::isovist::IsovistError;
use num::abs;

pub fn calculate_area(vertices: &Vec<&Point>) -> Result<f64, IsovistError> {
    if vertices.len() < 3 {
        return Err(IsovistError::new("Not enough vertices to form a polygon"));
    }

    let mut prev: Option<&Point> = None;
    let mut area: f64 = 0.0;
    for vert in vertices {
        if let Some(p_vert) = prev {
            area += *abs(vert.x * p_vert.y - vert.y * p_vert.x);
        }
        prev = Some(vert);
    }

    if let (Some(vert), Some(p_vert)) = (vertices.first(), prev) {
        area += *abs(vert.x * p_vert.y - vert.y * p_vert.x);
    } else {
        return Err(IsovistError::new(
            "Unexpeted error - no previous vertex after loop",
        ));
    }

    if !area.is_finite() {
        return Err(IsovistError::new(
            "Calculation failed, area ended up infinite or NaN",
        ));
    }

    Ok(0.5 * area)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn simple_area() {
        let vertices = vec![
            Point::new(0.0, 0.0),
            Point::new(0.0, 1.0),
            Point::new(1.0, 1.0),
            Point::new(1.0, 0.0),
        ];
        let area = calculate_area(&vertices.iter().collect()).expect("Calculation failed");
        assert_eq!(1.0, area);
    }

    #[test]
    fn area_around_origin() {
        let vertices = vec![
            Point::new(1.0, 1.0),
            Point::new(1.0, -1.0),
            Point::new(-1.0, -1.0),
            Point::new(-1.0, 1.0),
        ];
        let area = calculate_area(&vertices.iter().collect()).expect("Calculation failed");
        assert_eq!(4.0, area);
    }

    #[test]
    fn triangle() {
        let vertices = vec![
            Point::new(0.75, 1.0),
            Point::new(1.0, 0.0),
            Point::new(0.0, 0.0),
        ];
        let area = calculate_area(&vertices.iter().collect()).expect("Calculation failed");
        assert_eq!(0.5, area);
    }
}
