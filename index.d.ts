/**
 * DICOM to NIfTI Converter - TypeScript Type Definitions
 *
 * High-performance DICOM to NIfTI conversion with intelligent series recognition.
 * Powered by Rust with NAPI-RS bindings.
 */

/**
 * DICOM metadata extracted from a file.
 *
 * Provides read-only access to DICOM tags commonly used
 * for series identification and organization.
 */
export interface DicomMetadata {
  // Patient Information
  /** Patient ID (0010,0020) */
  readonly patientId: string | null;
  /** Patient Birth Date (0010,0030) */
  readonly patientBirthDate: string | null;
  /** Patient Sex (0010,0040) */
  readonly patientSex: string | null;
  /** Patient Age (0010,1010) */
  readonly patientAge: string | null;

  // Study Information
  /** Study Date (0008,0020) */
  readonly studyDate: string | null;
  /** Study Time (0008,0030) */
  readonly studyTime: string | null;
  /** Accession Number (0008,0050) */
  readonly accessionNumber: string | null;
  /** Modality (0008,0060) - CT, MR, etc. */
  readonly modality: string | null;
  /** Study Description (0008,1030) */
  readonly studyDescription: string | null;

  // Series Information
  /** Series Date (0008,0021) */
  readonly seriesDate: string | null;
  /** Series Time (0008,0031) */
  readonly seriesTime: string | null;
  /** Series Description (0008,103E) */
  readonly seriesDescription: string | null;
  /** Series Number (0020,0011) */
  readonly seriesNumber: number | null;

  // MR-specific Parameters
  /** MR Acquisition Type (0018,0023) - 2D or 3D */
  readonly mrAcquisitionType: string | null;
  /** Repetition Time in ms (0018,0080) */
  readonly repetitionTime: number | null;
  /** Echo Time in ms (0018,0081) */
  readonly echoTime: number | null;
  /** Inversion Time in ms (0018,0082) */
  readonly inversionTime: number | null;
  /** Contrast/Bolus Agent (0018,0010) */
  readonly contrastAgent: string | null;
  /** Pulse Sequence Name - vendor specific (0019,109C) */
  readonly pulseSequenceName: string | null;

  // Diffusion Parameters
  /** Diffusion b-value */
  readonly bValue: number | null;
  /** DTI diffusion directions count */
  readonly dtiDiffusionDirections: number | null;

  // Image Information
  /** Image Type (0008,0008) - e.g., ["ORIGINAL", "PRIMARY", "M"] */
  readonly imageType: string[];
  /** Instance Creation Time (0008,0013) */
  readonly instanceCreationTime: string | null;
  /** Image Orientation Patient (0020,0037) - direction cosines */
  readonly imageOrientation: number[] | null;
  /** Image Position Patient (0020,0032) - x,y,z coordinates */
  readonly imagePosition: number[] | null;

  // Vendor-specific
  /** Manufacturer Model Name (0008,1090) */
  readonly manufacturerModel: string | null;
  /** SWAN Phase Tag (0043,102F) - GE private tag */
  readonly swanPhaseTag: number | null;
  /** ASL Technique (0043,10A4) - GE private tag */
  readonly aslTechnique: string | null;
  /** Conversion Type (0008,0064) - used for ASL COLOR detection */
  readonly conversionType: string | null;
  /** Functional Processing Name (0051,1002) - used for CBF/rCBF/rCBV/MTT */
  readonly functionalProcessingName: string | null;

  // Methods
  /**
   * Get the parsed modality as a string.
   * @returns "CT", "MR", or null if invalid
   */
  getModalityString(): string | null;

  /**
   * Determine contrast status from tags and description.
   * @returns "CE" (contrast enhanced) or "NE" (non-enhanced)
   */
  getContrast(): string;

  /**
   * Generate a standardized study folder name.
   * @returns Folder name in format: PatientID_StudyDate_Modality_AccessionNumber
   */
  generateStudyFolder(): string;

  /**
   * Determine image orientation from direction cosines.
   * @returns "AXI", "SAG", "COR" (or with "r" suffix for reformatted), or null
   */
  getOrientation(): string | null;

  /**
   * Check if this is an original/primary image.
   * @returns true if first element of imageType is "ORIGINAL"
   */
  isOriginal(): boolean;

  /**
   * Check if this is a derived image.
   * @returns true if first element of imageType is "DERIVED"
   */
  isDerived(): boolean;

  /**
   * Check if this is a reformatted image.
   * @returns true if imageType contains "REFORMATTED"
   */
  isReformatted(): boolean;

  /**
   * Check if T1 FLAIR based on TR/TE thresholds.
   * @returns true if TR < 3000 and TE < 30
   */
  isT1Flair(): boolean;

  /**
   * Check if T2 FLAIR based on TE and inversion time.
   * @returns true if TE >= 80 and inversionTime is present
   */
  isT2Flair(): boolean;

  /**
   * Check if BRAVO/FSPGR sequence (GE T1-weighted 3D).
   * Checks pulseSequenceName for "BRAVO", "FSPGR", or "EFGRE3D".
   * @returns true if pulseSequenceName indicates BRAVO sequence
   */
  isBravo(): boolean;

  /**
   * Check if CUBE sequence.
   * Checks pulseSequenceName for "CUBE".
   * @returns true if pulseSequenceName indicates CUBE sequence
   */
  isCube(): boolean;
}

/**
 * Read DICOM metadata from a file.
 *
 * @param path - Path to the DICOM file
 * @returns DicomMetadata instance with extracted values
 * @throws Error if the file cannot be read or is not a valid DICOM file
 */
export function dicomMetadataFromFile(path: string): DicomMetadata;

/**
 * Result of converting a single DICOM series to NIfTI.
 *
 * Contains information about the conversion result for a single series.
 */
export interface SeriesConversionResult {
  /** Series UID */
  readonly seriesUid: string;

  /** Identified series name (e.g., "T1BRAVO_AXI") */
  readonly seriesName: string;

  /** Number of files in the series */
  readonly fileCount: number;

  /** Output NIfTI path (if successful) */
  readonly outputPath: string | null;

  /** Whether conversion was successful */
  readonly success: boolean;

  /** Error message if failed */
  readonly error: string | null;
}

/**
 * Result of converting a complete DICOM study to NIfTI.
 *
 * Contains summary statistics and metadata about the conversion process.
 */
export interface StudyConversionResult {
  /** Output study folder name */
  readonly studyFolder: string;

  /** Patient ID from DICOM tags */
  readonly patientId: string | null;

  /** Study date from DICOM tags */
  readonly studyDate: string | null;

  /** Total number of DICOM files processed */
  readonly totalFiles: number;

  /** Total number of series identified */
  readonly totalSeries: number;

  /** Number of successfully converted series */
  readonly successful: number;

  /** Number of failed conversions */
  readonly failed: number;

  /** Detailed results for each series */
  readonly seriesResults: SeriesConversionResult[];

  /**
   * Check if all series were successfully converted.
   * @returns true if no failures occurred
   */
  isComplete(): boolean;

  /**
   * Get the success rate as a percentage.
   * @returns Success rate from 0.0 to 100.0
   */
  successRate(): number;
}

/**
 * High-level manager for DICOM to NIfTI conversion.
 *
 * This class orchestrates the complete conversion pipeline:
 * 1. Scan input directory for DICOM files
 * 2. Group files by series
 * 3. Identify series type using strategy registry
 * 4. Convert each series to NIfTI format
 *
 * @example
 * ```typescript
 * import { ConvertManager } from 'dicom2nii';
 *
 * const manager = new ConvertManager();
 * const result = await manager.processDirectory('/path/to/dicom', '/path/to/output');
 * console.log(`Converted ${result.successful}/${result.totalSeries} series`);
 * ```
 */
export class ConvertManager {
  /**
   * Create a new ConvertManager with default settings.
   */
  constructor();

  /**
   * Process a directory of DICOM files.
   *
   * Scans the input directory for DICOM files, groups them by series,
   * identifies series types, and converts each to NIfTI format.
   *
   * @param inputDir - Path to directory containing DICOM files
   * @param outputDir - Path to output directory for NIfTI files
   * @returns Promise resolving to StudyConversionResult with conversion statistics
   * @throws Error if directories cannot be accessed
   */
  processDirectory(
    inputDir: string,
    outputDir: string
  ): Promise<StudyConversionResult>;

  /**
   * Identify the series type of a single DICOM file.
   *
   * @param path - Path to a DICOM file
   * @returns Promise resolving to identified series name (e.g., "T1BRAVO_AXI") or "unknown"
   */
  identifySeries(path: string): Promise<string>;

  /**
   * Get the number of registered processing strategies.
   * @returns Number of strategies in the registry
   */
  strategyCount(): number;
}

/**
 * Get the native library version.
 * @returns Version string (e.g., "3.0.0")
 */
export function getVersion(): string;

/**
 * Convenience function for one-line DICOM to NIfTI conversion.
 *
 * This is equivalent to creating a ConvertManager and calling processDirectory.
 *
 * @param inputDir - Path to directory containing DICOM files
 * @param outputDir - Path to output directory for NIfTI files
 * @returns Promise resolving to StudyConversionResult with conversion statistics
 *
 * @example
 * ```typescript
 * import { convertDirectory } from 'dicom2nii';
 *
 * const result = await convertDirectory('/path/to/dicom', '/path/to/output');
 * console.log(`Success rate: ${result.successRate()}%`);
 * ```
 */
export function convertDirectory(
  inputDir: string,
  outputDir: string
): Promise<StudyConversionResult>;
