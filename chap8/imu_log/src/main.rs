use std::collections::HashMap;

fn main() {

    // Sample gyro data provided by Claude
    let log: Vec<(&str, f64)> = vec![
        ("gyro_x", 0.011), ("gyro_y", 0.002), ("accel_z", 9.81),
        ("gyro_x", 0.009), ("gyro_y", 0.004), ("accel_z", 9.79),
        ("gyro_x", 0.010), ("gyro_y", 0.003), ("accel_z", 9.83),
        ("gyro_x", 0.012), ("gyro_y", 0.001), ("accel_z", 9.80),
        ("gyro_x", 0.008), ("gyro_y", 0.005), ("accel_z", 9.82),
    ];

    // Goal: Read raw sensor readings, group by channel, compute bias, and correct measurements

    // Step 1: Group channel data
    let mut imu_data = HashMap::new();
    for (channel_name, reading) in &log {
        let channel_readings = imu_data.entry(channel_name.to_string()).or_insert(Vec::new());
        channel_readings.push(*reading);
    }
    println!("\nStep 1: Group Sensor Data into a Hash Map");
    println!("{:?}", imu_data);

    // Step 2: Compute the mean of each channel
    let mut imu_data_means = HashMap::new();
    for (channel_name, readings) in &imu_data {
        imu_data_means.insert(channel_name.to_string(), compute_mean_from_f64_vector_slice(readings));
    }
    println!("\nStep 2: Compute Means of the Sensor Channel Data");
    println!("{:?}", imu_data_means);

    // Step 3: Make the output stable (set the order of the keys)
    let mut channel_keys: Vec<&String> = imu_data.keys().collect();
    channel_keys.sort();
    println!("\nStep 3: Set the Order of the Channel Keys");
    for channel_ref in channel_keys {
        println!("{channel_ref} mean: {:.4}", imu_data_means.get(channel_ref).copied().unwrap_or(0.0));
    }

    // Step 4: Remove the bias from the gyro-channels only
    for (channel_name, readings) in &mut imu_data {
        if channel_name.starts_with("gyro") {
            let mean = imu_data_means.get(channel_name).copied().unwrap_or(0.0);
            for r in readings {
                *r -= mean;
            }
        }
    }
    println!("\nStep 4: Subtract Means from the Gyro Data");
    println!("{:?}", imu_data);

    // Step 5: Look up a channel that might not exist
    look_up_channel(&imu_data, "gyro_x");
    look_up_channel(&imu_data, "mag_x");

    // Step 6: Pull out the axis letter
    for channel in ["gyro_x", "gyro_y", "accel_z", ""] {
        match axis_of(channel) {
            Some(axis) => println!("{channel} -> axis {axis}"),
            None => println!("{channel:?} -> no axis"),
        }
    }


}

fn compute_mean_from_f64_vector_slice(v: &[f64]) -> f64 {
    let mut total: f64 = 0.0;
    for k in v {
        total += k;
    }
    total / (v.len() as f64)
}

fn look_up_channel(map: &HashMap<String, Vec<f64>>, channel: &str) {
    match map.get(channel) {
        Some(readings) => println!("{channel}: {} readings", readings.len()),
        None => println!("No data for channel {channel}"),
    }
}

fn axis_of(channel: &str) -> Option<char> {
    channel.chars().last()
}

