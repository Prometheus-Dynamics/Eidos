//! Filters: blurs, denoising, tone adjustments and edges on the luma plane.

use eidos_filter::{
    BilateralConfig, BilateralFilter, BilateralSpatialSupport, BlurConfig, BorderMode, BoxBlur,
    Clahe, ClaheConfig, ContrastStretch, ContrastStretchConfig, DifferenceOfGaussians,
    DifferenceOfGaussiansConfig, EdgeArgs, EdgeConfig, EdgeKernel, EdgeLuma, EqualizeHistogram,
    FrameToFrameArgs, GammaConfig, GammaCorrection, GaussianBlur, HighBoostConfig,
    HighBoostSharpen, LaplacianOfGaussian, LaplacianOfGaussianConfig, LumaInPlaceArgs, MedianBlur,
    MinMaxNormalize, RecursiveGaussianBlur, RecursiveGaussianConfig, SobelEdges, SpeckleDenoise,
    SpeckleDenoiseConfig, UnsharpMask, UnsharpMaskConfig,
};

use super::op_nodes;
use crate::config::config_enum;

config_enum! {
    /// How filters read pixels outside the frame (`BorderMode`).
    pub enum Border: "eidos:border" {
        /// Repeat the edge pixel (`aaa|abcd|ddd`).
        Clamp = "clamp",
        /// Mirror including the edge pixel (`cba|abcd|dcb`).
        Mirror = "mirror",
        /// Wrap around (`bcd|abcd|abc`).
        Repeat = "repeat",
        /// Mirror without the edge pixel (`dcb|abcd|cba`), OpenCV's default.
        Reflect101 = "reflect101",
    }
}

impl Border {
    /// The Eidos border mode.
    pub fn mode(self) -> BorderMode {
        match self {
            Self::Clamp => BorderMode::Clamp,
            Self::Mirror => BorderMode::Mirror,
            Self::Repeat => BorderMode::Repeat,
            Self::Reflect101 => BorderMode::Reflect101,
        }
    }
}

config_enum! {
    /// Edge operator of `filter.edges`.
    pub enum EdgeOperator: "eidos:edge_operator" {
        Sobel = "sobel",
        Laplacian = "laplacian",
        Scharr = "scharr",
        Prewitt = "prewitt",
        Roberts = "roberts",
    }
}

impl EdgeOperator {
    /// The Eidos edge kernel.
    pub fn kernel(self) -> EdgeKernel {
        match self {
            Self::Sobel => EdgeKernel::Sobel,
            Self::Laplacian => EdgeKernel::Laplacian,
            Self::Scharr => EdgeKernel::Scharr,
            Self::Prewitt => EdgeKernel::Prewitt,
            Self::Roberts => EdgeKernel::Roberts,
        }
    }
}

op_nodes! {
    plugin FilterNodes;

    /// Gaussian blur of the luma plane.
    luma gaussian_blur("filter.gaussian_blur", "Gaussian blur", GaussianBlurState)
    GaussianBlurConfig {
        /// Kernel radius in pixels; the kernel is `2 * radius + 1` wide.
        radius: u32 = 2, range(1, 31);
        /// Pixels outside the frame.
        border: Border = Border::Reflect101;
    }
    op GaussianBlur = |config| GaussianBlur::new(BlurConfig {
        radius: config.radius,
        border: config.border.mode(),
    }),
    apply |op, src, dst| op.apply(FrameToFrameArgs { src, dst });

    /// Box (mean) blur of the luma plane.
    luma box_blur("filter.box_blur", "Box blur", BoxBlurState)
    BoxBlurConfig {
        /// Window radius in pixels; the window is `2 * radius + 1` wide.
        radius: u32 = 2, range(1, 63);
        /// Pixels outside the frame.
        border: Border = Border::Reflect101;
    }
    op BoxBlur = |config| BoxBlur::new(BlurConfig {
        radius: config.radius,
        border: config.border.mode(),
    }),
    apply |op, src, dst| op.apply(FrameToFrameArgs { src, dst });

    /// Median blur of the luma plane.
    luma median_blur("filter.median_blur", "Median blur", MedianBlurState)
    MedianBlurConfig {
        /// Window radius in pixels; the window is `2 * radius + 1` wide.
        radius: u32 = 1, range(1, 15);
        /// Pixels outside the frame.
        border: Border = Border::Reflect101;
    }
    op MedianBlur = |config| MedianBlur::new(BlurConfig {
        radius: config.radius,
        border: config.border.mode(),
    }),
    apply |op, src, dst| op.apply(FrameToFrameArgs { src, dst });

    /// Edge-preserving bilateral filter of the luma plane.
    luma bilateral("filter.bilateral", "Bilateral filter", BilateralState)
    BilateralNodeConfig {
        /// Window radius in pixels.
        radius: u32 = 2, range(1, 15);
        /// Spatial Gaussian sigma, in pixels.
        spatial_sigma: f32 = 3.0, range(0.01, 100.0);
        /// Range (luma difference) Gaussian sigma.
        range_sigma: f32 = 25.0, range(0.01, 255.0);
        /// Sample a disc of `radius` (OpenCV's support) instead of the square window.
        disc: bool = true;
        /// Pixels outside the frame.
        border: Border = Border::Reflect101;
    }
    op BilateralFilter = |config| BilateralFilter::new(BilateralConfig {
        radius: config.radius,
        spatial_sigma: config.spatial_sigma,
        range_sigma: config.range_sigma,
        border: config.border.mode(),
        spatial_support: if config.disc {
            BilateralSpatialSupport::Disc
        } else {
            BilateralSpatialSupport::Square
        },
    }),
    apply |op, src, dst| op.apply(FrameToFrameArgs { src, dst });

    /// Recursive (IIR) Gaussian blur of the luma plane, clamping at the
    /// frame edge; its cost does not grow with sigma.
    luma recursive_gaussian("filter.recursive_gaussian", "Recursive Gaussian blur", RecursiveGaussianState)
    RecursiveGaussianNodeConfig {
        /// Gaussian sigma in pixels.
        sigma: f32 = 2.0, range(0.1, 200.0);
    }
    op RecursiveGaussianBlur = |config| RecursiveGaussianBlur::new(RecursiveGaussianConfig {
        sigma: config.sigma,
        border: BorderMode::Clamp,
    }),
    apply |op, src, dst| op.apply(FrameToFrameArgs { src, dst });

    /// Speckle denoise: replaces isolated outliers with the local median.
    luma speckle_denoise("filter.speckle_denoise", "Speckle denoise", SpeckleDenoiseState)
    SpeckleDenoiseNodeConfig {
        /// Window radius in pixels.
        radius: u32 = 1, range(1, 7);
        /// Smallest difference from the local median that counts as speckle.
        threshold: u8 = 24, range(0, 255);
        /// Pixels outside the frame.
        border: Border = Border::Reflect101;
    }
    op SpeckleDenoise = |config| SpeckleDenoise::new(SpeckleDenoiseConfig {
        radius: config.radius,
        threshold: config.threshold,
        border: config.border.mode(),
    }),
    apply |op, src, dst| op.apply(FrameToFrameArgs { src, dst });

    /// Difference of Gaussians (band-pass) of the luma plane.
    luma difference_of_gaussians("filter.difference_of_gaussians", "Difference of Gaussians", DifferenceOfGaussiansState)
    DifferenceOfGaussiansNodeConfig {
        /// Radius of the narrow Gaussian; at most `large_radius`.
        small_radius: u32 = 1, range(1, 31);
        /// Radius of the wide Gaussian.
        large_radius: u32 = 3, range(1, 31);
        /// Pixels outside the frame.
        border: Border = Border::Reflect101;
    }
    op DifferenceOfGaussians = |config| DifferenceOfGaussians::new(DifferenceOfGaussiansConfig {
        small_radius: config.small_radius,
        large_radius: config.large_radius,
        border: config.border.mode(),
    }),
    apply |op, src, dst| op.apply(FrameToFrameArgs { src, dst });

    /// Gamma correction of the luma plane.
    luma_in_place gamma("filter.gamma", "Gamma correction", GammaState)
    GammaNodeConfig {
        /// Output is `255 * (input / 255) ^ gamma`.
        gamma: f32 = 1.0, range(0.01, 10.0);
    }
    op GammaCorrection = |config| GammaCorrection::new(GammaConfig { gamma: config.gamma }),
    apply |op, src, dst| op.apply(LumaInPlaceArgs { frame: dst });

    /// Histogram equalization of the luma plane.
    luma_in_place equalize_histogram("filter.equalize_histogram", "Histogram equalization", EqualizeHistogramState)
    EqualizeHistogramConfig {}
    op EqualizeHistogram = |_config| EqualizeHistogram::new(),
    apply |op, src, dst| op.apply(LumaInPlaceArgs { frame: dst });

    /// Linear contrast stretch of `low..=high` to the full luma range.
    luma_in_place contrast_stretch("filter.contrast_stretch", "Contrast stretch", ContrastStretchState)
    ContrastStretchNodeConfig {
        /// Luma mapped to 0; below `high`.
        low: u8 = 16, range(0, 254);
        /// Luma mapped to 255.
        high: u8 = 235, range(1, 255);
    }
    op ContrastStretch = |config| ContrastStretch::new(ContrastStretchConfig {
        low: config.low,
        high: config.high,
    }),
    apply |op, src, dst| op.apply(LumaInPlaceArgs { frame: dst });

    /// Min-max normalization of the luma plane to the full range.
    luma_in_place min_max_normalize("filter.min_max_normalize", "Min-max normalize", MinMaxNormalizeState)
    MinMaxNormalizeConfig {}
    op MinMaxNormalize = |_config| MinMaxNormalize::new(),
    apply |op, src, dst| op.apply(LumaInPlaceArgs { frame: dst }).map(|_| ());

    /// Contrast-limited adaptive histogram equalization (CLAHE).
    luma_in_place clahe("filter.clahe", "CLAHE", ClaheState)
    ClaheNodeConfig {
        /// Tile width in pixels.
        tile_width: u32 = 64, range(8, 4096);
        /// Tile height in pixels.
        tile_height: u32 = 64, range(8, 4096);
        /// Per-bin clip limit; 0 turns clipping off.
        clip_limit: u32 = 40, range(0, 65535);
    }
    op Clahe = |config| Clahe::new(ClaheConfig::pixel_tiles(
        config.tile_width,
        config.tile_height,
        config.clip_limit,
    )),
    apply |op, src, dst| op.apply(LumaInPlaceArgs { frame: dst });

    /// Unsharp mask sharpening of the luma plane.
    luma_in_place unsharp_mask("filter.unsharp_mask", "Unsharp mask", UnsharpMaskState)
    UnsharpMaskNodeConfig {
        /// Blur radius in pixels.
        radius: u32 = 2, range(1, 31);
        /// Strength: output is `input + amount * (input - blurred)`.
        amount: f32 = 1.0, range(0.0, 10.0);
        /// Pixels outside the frame.
        border: Border = Border::Reflect101;
    }
    op UnsharpMask = |config| UnsharpMask::new(UnsharpMaskConfig {
        radius: config.radius,
        amount: config.amount,
        border: config.border.mode(),
    }),
    apply |op, src, dst| op.apply(LumaInPlaceArgs { frame: dst });

    /// High-boost sharpening of the luma plane.
    luma_in_place high_boost("filter.high_boost", "High-boost sharpen", HighBoostState)
    HighBoostNodeConfig {
        /// Blur radius in pixels.
        radius: u32 = 2, range(1, 31);
        /// Boost factor, at least 1: output is `boost * input - blurred`.
        boost: f32 = 1.5, range(1.0, 10.0);
        /// Pixels outside the frame.
        border: Border = Border::Reflect101;
    }
    op HighBoostSharpen = |config| HighBoostSharpen::new(HighBoostConfig {
        radius: config.radius,
        boost: config.boost,
        border: config.border.mode(),
    }),
    apply |op, src, dst| op.apply(LumaInPlaceArgs { frame: dst });

    /// Sobel gradient magnitude of the luma plane.
    edge sobel("filter.sobel", "Sobel edges", SobelState)
    SobelConfig {}
    op SobelEdges = |_config| SobelEdges::new(),
    apply |op, src, dst| op.apply(EdgeArgs { src, dst });

    /// Gradient magnitude with a choice of operator.
    edge edges("filter.edges", "Edge magnitude", EdgesState)
    EdgesConfig {
        /// Edge operator.
        operator: EdgeOperator = EdgeOperator::Sobel;
        /// Pixels outside the frame.
        border: Border = Border::Reflect101;
    }
    op EdgeLuma = |config| EdgeLuma::new(EdgeConfig {
        kernel: config.operator.kernel(),
        border: config.border.mode(),
    }),
    apply |op, src, dst| op.apply(EdgeArgs { src, dst });

    /// Laplacian of Gaussian of the luma plane.
    edge laplacian_of_gaussian("filter.laplacian_of_gaussian", "Laplacian of Gaussian", LaplacianOfGaussianState)
    LaplacianOfGaussianNodeConfig {
        /// Gaussian radius in pixels.
        radius: u32 = 2, range(1, 31);
        /// Pixels outside the frame.
        border: Border = Border::Reflect101;
    }
    op LaplacianOfGaussian = |config| LaplacianOfGaussian::new(LaplacianOfGaussianConfig {
        radius: config.radius,
        border: config.border.mode(),
    }),
    apply |op, src, dst| op.apply(EdgeArgs { src, dst });
}
