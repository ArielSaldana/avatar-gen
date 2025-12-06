use sha3::{Digest, Keccak256};
use std::fmt::Write;

/// Generates a deterministic SVG avatar from an Ethereum address
pub struct AvatarGenerator {
    size: u32,
}

impl AvatarGenerator {
    pub fn new(size: u32) -> Self {
        Self { size }
    }

    /// Generate SVG avatar from Ethereum address
    pub fn generate(&self, eth_address: &str) -> Result<String, String> {
        let address = self.normalize_address(eth_address)?;
        let hash = self.hash_address(&address);

        let colors = self.generate_color_palette(&hash);
        let shapes = self.generate_shapes(&hash);

        Ok(self.create_svg(&colors, &shapes))
    }

    fn normalize_address(&self, addr: &str) -> Result<String, String> {
        let cleaned = addr.trim().to_lowercase();
        let without_prefix = cleaned.strip_prefix("0x").unwrap_or(&cleaned);

        if without_prefix.len() != 40 {
            return Err("Invalid Ethereum address length".to_string());
        }

        if !without_prefix.chars().all(|c| c.is_ascii_hexdigit()) {
            return Err("Invalid Ethereum address characters".to_string());
        }

        Ok(without_prefix.to_string())
    }

    fn hash_address(&self, address: &str) -> Vec<u8> {
        let mut hasher = Keccak256::new();
        hasher.update(address.as_bytes());
        hasher.finalize().to_vec()
    }

    fn generate_color_palette(&self, hash: &[u8]) -> Vec<String> {
        let hue1 = (hash[0] as f32 / 255.0) * 360.0;
        let hue2 = (hue1 + 30.0 + (hash[1] as f32 / 255.0) * 60.0) % 360.0;
        let hue3 = (hue2 + 30.0 + (hash[2] as f32 / 255.0) * 60.0) % 360.0;

        let saturation = 65.0 + (hash[3] as f32 / 255.0) * 25.0;
        let lightness1 = 50.0 + (hash[4] as f32 / 255.0) * 20.0;
        let lightness2 = 40.0 + (hash[5] as f32 / 255.0) * 30.0;
        let lightness3 = 55.0 + (hash[6] as f32 / 255.0) * 20.0;

        vec![
            format!("hsl({:.1}, {:.1}%, {:.1}%)", hue1, saturation, lightness1),
            format!("hsl({:.1}, {:.1}%, {:.1}%)", hue2, saturation, lightness2),
            format!("hsl({:.1}, {:.1}%, {:.1}%)", hue3, saturation, lightness3),
        ]
    }

    fn generate_shapes(&self, hash: &[u8]) -> ShapeConfig {
        let shape_type = hash[7] % 3;
        let rotation = (hash[8] as f32 / 255.0) * 360.0;
        let scale = 0.8 + (hash[9] as f32 / 255.0) * 0.4;
        let offset_x = -0.1 + (hash[10] as f32 / 255.0) * 0.2;
        let offset_y = -0.1 + (hash[11] as f32 / 255.0) * 0.2;

        let complexity = 3 + (hash[12] % 5);
        let wave_amplitude = 0.1 + (hash[13] as f32 / 255.0) * 0.3;
        let wave_frequency = 2.0 + (hash[14] as f32 / 255.0) * 4.0;

        ShapeConfig {
            shape_type,
            rotation,
            scale,
            offset_x,
            offset_y,
            complexity,
            wave_amplitude,
            wave_frequency,
        }
    }

    fn create_svg(&self, colors: &[String], shapes: &ShapeConfig) -> String {
        let size = self.size;
        let center = size as f32 / 2.0;

        let mut svg = String::new();
        writeln!(svg, r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 {} {}">"#, size, size).unwrap();

        // Background gradient
        writeln!(svg, "  <defs>").unwrap();
        writeln!(svg, r#"    <radialGradient id="bg" cx="50%" cy="50%" r="50%">"#).unwrap();
        writeln!(svg, r#"      <stop offset="0%" style="stop-color:{};stop-opacity:1" />"#, colors[0]).unwrap();
        writeln!(svg, r#"      <stop offset="100%" style="stop-color:{};stop-opacity:1" />"#, colors[1]).unwrap();
        writeln!(svg, "    </radialGradient>").unwrap();
        writeln!(svg, "  </defs>").unwrap();

        writeln!(svg, r#"  <rect width="{}" height="{}" fill="url(#bg)"/>"#, size, size).unwrap();

        // Generate unique shape overlay
        let shape_svg = match shapes.shape_type {
            0 => self.generate_polygon(center, shapes, colors),
            1 => self.generate_wave_circle(center, shapes, colors),
            _ => self.generate_organic_blob(center, shapes, colors),
        };

        writeln!(svg, "{}", shape_svg).unwrap();
        writeln!(svg, "</svg>").unwrap();

        svg
    }

    fn generate_polygon(&self, center: f32, config: &ShapeConfig, colors: &[String]) -> String {
        let radius = center * config.scale * 0.7;
        let sides = config.complexity as usize;

        let mut points = String::new();
        for i in 0..sides {
            let angle = (i as f32 / sides as f32) * 2.0 * std::f32::consts::PI + config.rotation.to_radians();
            let x = center + (center * config.offset_x) + radius * angle.cos();
            let y = center + (center * config.offset_y) + radius * angle.sin();
            write!(points, "{:.2},{:.2} ", x, y).unwrap();
        }

        format!(r#"  <polygon points="{}" fill="{}" opacity="0.6" transform="rotate({} {} {})"/>"#,
                points.trim(), colors[2], config.rotation, center, center)
    }

    fn generate_wave_circle(&self, center: f32, config: &ShapeConfig, colors: &[String]) -> String {
        let radius = center * config.scale * 0.6;
        let points = 60;

        let mut path = String::from("M ");
        for i in 0..=points {
            let angle = (i as f32 / points as f32) * 2.0 * std::f32::consts::PI;
            let wave = (angle * config.wave_frequency).sin() * radius * config.wave_amplitude;
            let r = radius + wave;
            let x = center + (center * config.offset_x) + r * angle.cos();
            let y = center + (center * config.offset_y) + r * angle.sin();

            if i == 0 {
                write!(path, "{:.2},{:.2} ", x, y).unwrap();
            } else {
                write!(path, "L {:.2},{:.2} ", x, y).unwrap();
            }
        }
        path.push_str("Z");

        format!(r#"  <path d="{}" fill="{}" opacity="0.5"/>"#, path, colors[2])
    }

    fn generate_organic_blob(&self, center: f32, config: &ShapeConfig, colors: &[String]) -> String {
        let base_radius = center * config.scale * 0.65;
        let points = 8;

        let mut path = String::from("M ");
        let mut coords = Vec::new();

        for i in 0..points {
            let angle = (i as f32 / points as f32) * 2.0 * std::f32::consts::PI;
            let variation = 0.7 + (((i as f32 + config.rotation) * 1.3).sin() * 0.5 + 0.5) * 0.6;
            let r = base_radius * variation;
            let x = center + (center * config.offset_x) + r * angle.cos();
            let y = center + (center * config.offset_y) + r * angle.sin();
            coords.push((x, y));
        }

        // Create smooth curves using quadratic bezier
        for i in 0..points {
            let (x1, y1) = coords[i];
            let (x2, y2) = coords[(i + 1) % points];

            if i == 0 {
                write!(path, "{:.2},{:.2} ", x1, y1).unwrap();
            }

            let cx = (x1 + x2) / 2.0;
            let cy = (y1 + y2) / 2.0;
            write!(path, "Q {:.2},{:.2} {:.2},{:.2} ", x1, y1, cx, cy).unwrap();
        }

        path.push_str("Z");
        format!(r#"  <path d="{}" fill="{}" opacity="0.55"/>"#, path, colors[2])
    }
}

struct ShapeConfig {
    shape_type: u8,
    rotation: f32,
    scale: f32,
    offset_x: f32,
    offset_y: f32,
    complexity: u8,
    wave_amplitude: f32,
    wave_frequency: f32,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_generate_avatar() {
        let genav = AvatarGenerator::new(400);
        let result = genav.generate("0x742d35Cc6634C0532925a3b844Bc9e7595f0bEb");
        assert!(result.is_ok());
        assert!(result.unwrap().contains("<svg"));
    }

    #[test]
    fn test_invalid_address() {
        let genav = AvatarGenerator::new(400);
        let result = genav.generate("invalid");
        assert!(result.is_err());
    }
}

// Example usage in main - generates 100 random Ethereum addresses and saves SVGs
use std::fs;
use std::path::Path;

fn main() {
    let generator = AvatarGenerator::new(400);

    // Create svgs directory if it doesn't exist
    let output_dir = "svgs";
    if let Err(e) = fs::create_dir_all(output_dir) {
        eprintln!("Failed to create directory: {}", e);
        return;
    }

    println!("Generating 100 avatar SVGs...");

    for i in 0..100 {
        // Generate a pseudo-random Ethereum address
        let address = generate_random_eth_address(i);

        match generator.generate(&address) {
            Ok(svg) => {
                let filename = format!("{}/avatar_{:03}.svg", output_dir, i);
                match fs::write(&filename, svg) {
                    Ok(_) => {
                        if (i + 1) % 10 == 0 {
                            println!("Generated {} avatars...", i + 1);
                        }
                    }
                    Err(e) => eprintln!("Failed to write {}: {}", filename, e),
                }
            }
            Err(e) => eprintln!("Error generating avatar {}: {}", i, e),
        }
    }

    println!("✓ Successfully generated 100 avatars in /{}/", output_dir);
}

fn generate_random_eth_address(seed: u32) -> String {
    // Generate deterministic but varied addresses using the seed
    let mut hasher = Keccak256::new();
    hasher.update(seed.to_le_bytes());
    hasher.update(b"avatar_generation_seed");
    let hash = hasher.finalize();

    format!("0x{}", hex::encode(&hash[..20]))
}

// Helper function to encode bytes as hex
mod hex {
    pub fn encode(bytes: &[u8]) -> String {
        bytes.iter()
            .map(|b| format!("{:02x}", b))
            .collect()
    }
}