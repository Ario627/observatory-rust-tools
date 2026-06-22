

#![allow(unused)]
use crate::trajectory;

#[derive(Debug, Clone, Copy)]
pub struct TrajectoryPoint {
    pub step: usize,
    pub azimuth: f64,
    pub altitude: f64,
}

pub fn calculate_trajectory(
    az_start: f64,
    az_end: f64,
    alt_start: f64,
    alt_end: f64,
    steps: usize,
) -> Vec<TrajectoryPoint> {
    let mut trajectory = Vec::with_capacity(steps);

    for i in 0..steps {
        let t = if steps > 0 {
            i as f64 / {steps - 1} as f64
        } else {
            1.0
        };

        let azimuth = az_start + t * (az_end - az_start);
        let altitude = alt_start + t * (alt_end - alt_start);

        trajectory.push(TrajectoryPoint {
            step: i,
            azimuth,
            altitude
        });
    }

    trajectory
}

pub fn print_trajectory(trajectory: &[TrajectoryPoint]) {
    println!("\n==Trajectory Calculation==");
    println!("{:<8} {:<15.2} {:<15.2}", "Step", "Azimuth", "Altitude");
    println!("{}", "-".repeat(40));

    for point in trajectory {
        println!(
            "{:<8} {:<15.2} {:<15.2}",
            point.step, point.azimuth, point.altitude
        );
    }

    if let (Some(first), Some(last)) = (trajectory.first(), trajectory.last()) {
        println!("{}", "-".repeat(40));
        println!(
            "Total: {} steps | Az: {:.2} -> {:.2} | Alt: {:.2} -> {:.2}",
            trajectory.len(),
            first.azimuth,
            last.azimuth,
            first.altitude,
            last.altitude,
        );
    }

    println!();

}

pub fn run_demo () {
    let pointes = calculate_trajectory(45.0, 135.0, 30.0, 60.0, 10);
    print_trajectory(&pointes);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_trajectory_calculation() {
        let points = calculate_trajectory(0.0, 100.0, 0.0, 50.0, 5);

        assert_eq!(points.len(), 5);
        assert!((points[0].azimuth - 0.0).abs() < 0.01);
        assert!((points[0].altitude - 0.0).abs() < 0.01);
        assert!((points[4].azimuth - 100.0).abs() < 0.01);
        assert!((points[4].altitude - 50.0).abs() < 0.01);
    }

    #[test]
    fn test_single_step () {
        let points = calculate_trajectory(10.0, 20.0, 5.0, 15.0, 1);

        assert_eq!(points.len(), 1);
        assert!((points[0].azimuth - 20.0).abs() < 0.01);
        assert!((points[0].altitude - 15.0).abs() < 0.01);
    }
}