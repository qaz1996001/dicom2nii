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
  /** Patient ID (0010,0020) */
  readonly patientId: string | null;

  /** Patient Birth Date (0010,0030) */
  readonly patientBirthDate: string | null;

  /** Patient Sex (0010,0040) */
  readonly patientSex: string | null;

  /** Patient Age (0010,1010) */
  readonly patientAge: string | null;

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

  /** Series Date (0008,0021) */
  readonly seriesDate: string | null;

  /** Series Time (0008,0031) */
  readonly seriesTime: string | null;

  /** Series Description (0008,103E) */
  readonly seriesDescription: string | null;

  /** Series Number (0020,0011) */
  readonly seriesNumber: number | null;

  /** Image Type (0008,0008) */
  readonly imageType: string[];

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

  /** Pulse Sequence Name - vendor specific */
  readonly pulseSequenceName: string | null;

  /** Diffusion b-value */
  readonly bValue: number | null;

  /** DTI diffusion directions count */
  readonly dtiDiffusionDirections: number | null;

  /** Manufacturer Model Name (0008,1090) */
  readonly manufacturerModel: string | null;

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
