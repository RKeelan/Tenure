//! Reading a height grid from a 16-bit greyscale PNG height image.

use std::fmt;
use std::io::Cursor;

use super::{HEIGHT_LIMIT, HeightGrid, PlaneError, layout};
use crate::geom::Rect;

/// How a height image's grey levels map to heights: level `v` is `offset + v × step`
/// centimetres.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct HeightScale {
    /// The height of grey level 0, in centimetres.
    pub offset: i32,
    /// The centimetres between consecutive grey levels. It must be positive.
    pub step: i32,
}

/// Why a height image cannot be read.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum HeightImageError {
    /// The plane cannot have a grid.
    Plane(PlaneError),
    /// The scale's step is not positive.
    InvalidStep {
        /// The step.
        step: i32,
    },
    /// The scale maps some grey level beyond [`HEIGHT_LIMIT`].
    HeightOutOfRange {
        /// The height of grey level 0, in centimetres.
        lowest: i64,
        /// The height of the highest grey level, in centimetres.
        highest: i64,
    },
    /// The data is not a PNG image, or is damaged.
    Decode(String),
    /// The image is not greyscale without alpha.
    NotGreyscale,
    /// The image does not have 16 bits a sample.
    NotSixteenBit {
        /// The bits a sample it has.
        bits: u8,
    },
    /// The image's size is not the grid's, one pixel for each cell.
    WrongSize {
        /// The grid's columns and rows.
        expected: (u32, u32),
        /// The image's width and height.
        found: (u32, u32),
    },
}

impl HeightGrid {
    /// Reads the grid for `plane` from a 16-bit greyscale PNG, one pixel for each cell, with the
    /// top row of pixels the northernmost row of cells. Grey level `v` is the height
    /// `scale.offset + v × scale.step` centimetres.
    pub fn from_png(
        plane: Rect,
        png: &[u8],
        scale: HeightScale,
    ) -> Result<HeightGrid, HeightImageError> {
        let (origin, columns, rows) = layout(plane).map_err(HeightImageError::Plane)?;
        if scale.step <= 0 {
            return Err(HeightImageError::InvalidStep { step: scale.step });
        }
        let lowest = i64::from(scale.offset);
        let highest = lowest + i64::from(u16::MAX) * i64::from(scale.step);
        let limit = i64::from(HEIGHT_LIMIT);
        if lowest < -limit || highest > limit {
            return Err(HeightImageError::HeightOutOfRange { lowest, highest });
        }

        let decode = |e: png::DecodingError| HeightImageError::Decode(e.to_string());
        let mut reader = png::Decoder::new(Cursor::new(png))
            .read_info()
            .map_err(decode)?;
        let info = reader.info();
        if info.color_type != png::ColorType::Grayscale {
            return Err(HeightImageError::NotGreyscale);
        }
        if info.bit_depth != png::BitDepth::Sixteen {
            return Err(HeightImageError::NotSixteenBit {
                bits: info.bit_depth as u8,
            });
        }
        if (info.width, info.height) != (columns, rows) {
            return Err(HeightImageError::WrongSize {
                expected: (columns, rows),
                found: (info.width, info.height),
            });
        }
        let size = reader
            .output_buffer_size()
            .ok_or_else(|| HeightImageError::Decode("the image is too large".to_string()))?;
        let mut buffer = vec![0; size];
        let frame = reader.next_frame(&mut buffer).map_err(decode)?;

        let width = columns as usize;
        let mut heights = vec![0; width * rows as usize];
        for (y, line) in buffer
            .chunks_exact(frame.line_size)
            .take(rows as usize)
            .enumerate()
        {
            let row = rows as usize - 1 - y;
            for (x, sample) in line.as_chunks::<2>().0.iter().take(width).enumerate() {
                let level = i32::from(u16::from_be_bytes(*sample));
                heights[row * width + x] = scale.offset + level * scale.step;
            }
        }
        Ok(HeightGrid {
            origin,
            columns,
            rows,
            heights,
        })
    }
}

impl fmt::Display for HeightImageError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Plane(e) => e.fmt(f),
            Self::InvalidStep { step } => write!(f, "the height step {step} cm is not positive"),
            Self::HeightOutOfRange { lowest, highest } => write!(
                f,
                "the height scale runs from {lowest} cm to {highest} cm, beyond the limit"
            ),
            Self::Decode(message) => write!(f, "the height image could not be read: {message}"),
            Self::NotGreyscale => write!(f, "the height image is not greyscale"),
            Self::NotSixteenBit { bits } => {
                write!(f, "the height image has {bits}-bit samples, not 16-bit")
            }
            Self::WrongSize { expected, found } => write!(
                f,
                "the height image is {} by {} pixels but the grid is {} by {} cells",
                found.0, found.1, expected.0, expected.1
            ),
        }
    }
}

impl std::error::Error for HeightImageError {}
