use std::fs::File;
use std::io::{BufWriter, Write};

pub fn generate_sample_csv(path: &str) -> std::io::Result<()> {
    let file = File::create(path)?;
    let mut writer = BufWriter::new(file);

    // Write header
    writeln!(writer, "Timestamp,Category,Value,Accuracy,Status")?;

    // Categories for random data
    let categories = ["Sensors", "Network", "Storage", "Compute", "Security"];
    let statuses = ["Success", "Warning", "Error", "Pending"];

    // Generate 100 rows of data
    for i in 0..100 {
        let timestamp = 1700000000 + (i * 60);
        let category = categories[i % categories.len()];
        let value = (i as f64 * 1.5 + 10.0) % 100.0;
        let accuracy = 0.85 + (i as f64 * 0.001) % 0.15;
        let status = statuses[i % statuses.len()];

        writeln!(
            writer,
            "{},{},{:.2},{:.4},{}",
            timestamp, category, value, accuracy, status
        )?;
    }

    writer.flush()?;
    Ok(())
}
