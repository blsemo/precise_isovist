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
            area += *vert.x * *p_vert.y - *vert.y * *p_vert.x;
        }
        prev = Some(vert);
    }

    if let (Some(vert), Some(p_vert)) = (vertices.first(), prev) {
        area += *vert.x * *p_vert.y - *vert.y * *p_vert.x;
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

    Ok(0.5 * abs(area))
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

    #[test]
    fn complex_structure() {
        let vertices = vec![
            Point::new(0.0, 0.0),
            Point::new(-0.5, 1.0),
            Point::new(1.0, 1.0),
            Point::new(0.5, 0.5),
            Point::new(1.5, 0.5),
            Point::new(1.8, 0.3),
            Point::new(1.2, -0.3),
        ];
        let area = calculate_area(&vertices.iter().collect()).expect("Calculation failed");
        assert_eq!(1.675, area); // value calculated manually using rectangles and triangles.
    }

    #[test]
    fn test_edge_cases() {
        let empty = calculate_area(&vec![]);
        assert_eq!(
            empty.expect_err("Error not reported").msg,
            "Not enough vertices to form a polygon"
        );

        let vertices_2 = vec![Point::new(1.0, 1.0), Point::new(1.0, 2.0)];
        let result2 = calculate_area(&vertices_2.iter().collect()).expect_err("Error not reported");
        assert_eq!(result2.msg, "Not enough vertices to form a polygon");

        let vertices_line = vec![
            Point::new(1.0, 1.0),
            Point::new(1.0, 2.0),
            Point::new(1.0, 1.5),
        ];
        let result_line =
            calculate_area(&vertices_line.iter().collect()).expect("Calculation failed");
        assert_eq!(0.0, result_line);
    }
}
