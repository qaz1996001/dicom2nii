"""Tests for native enum bindings.

This module tests the PyO3 enum wrappers: ModalityEnum, ContrastEnum, ImageOrientationEnum.
"""

import pytest
from dicom2nii import is_native_available

# Skip all tests in this module if native is not available
pytestmark = pytest.mark.skipif(
    not is_native_available(), reason="Native backend not available"
)


class TestModalityEnum:
    """Tests for ModalityEnum enum."""

    def test_from_str_ct(self):
        """Test ModalityEnum.from_str with 'CT'."""
        from dicom2nii import ModalityEnum

        result = ModalityEnum.from_str("CT")
        assert result == ModalityEnum.CT

    def test_from_str_mr(self):
        """Test ModalityEnum.from_str with 'MR'."""
        from dicom2nii import ModalityEnum

        result = ModalityEnum.from_str("MR")
        assert result == ModalityEnum.MR

    def test_from_str_mri(self):
        """Test ModalityEnum.from_str with 'MRI' (alias for MR)."""
        from dicom2nii import ModalityEnum

        result = ModalityEnum.from_str("MRI")
        assert result == ModalityEnum.MR

    def test_from_str_case_insensitive(self):
        """Test ModalityEnum.from_str is case insensitive."""
        from dicom2nii import ModalityEnum

        assert ModalityEnum.from_str("ct") == ModalityEnum.CT
        assert ModalityEnum.from_str("Ct") == ModalityEnum.CT
        assert ModalityEnum.from_str("mr") == ModalityEnum.MR
        assert ModalityEnum.from_str("Mr") == ModalityEnum.MR

    def test_from_str_invalid(self):
        """Test ModalityEnum.from_str raises ValueError for invalid input."""
        from dicom2nii import ModalityEnum

        with pytest.raises(ValueError, match="Unknown modality"):
            ModalityEnum.from_str("INVALID")

    def test_from_str_empty(self):
        """Test ModalityEnum.from_str raises ValueError for empty string."""
        from dicom2nii import ModalityEnum

        with pytest.raises(ValueError):
            ModalityEnum.from_str("")

    def test_str_repr(self):
        """Test __str__ and __repr__ methods."""
        from dicom2nii import ModalityEnum

        assert str(ModalityEnum.CT) == "CT"
        assert str(ModalityEnum.MR) == "MR"
        assert repr(ModalityEnum.CT) == "ModalityEnum.CT"
        assert repr(ModalityEnum.MR) == "ModalityEnum.MR"

    def test_equality(self):
        """Test equality comparison."""
        from dicom2nii import ModalityEnum

        assert ModalityEnum.CT == ModalityEnum.CT
        assert ModalityEnum.MR == ModalityEnum.MR
        assert ModalityEnum.CT != ModalityEnum.MR

    def test_hash(self):
        """Test hash consistency."""
        from dicom2nii import ModalityEnum

        # Same values should have same hash
        assert hash(ModalityEnum.CT) == hash(ModalityEnum.CT)
        assert hash(ModalityEnum.MR) == hash(ModalityEnum.MR)

        # Can be used in sets and dicts
        s = {ModalityEnum.CT, ModalityEnum.MR}
        assert len(s) == 2
        assert ModalityEnum.CT in s


class TestContrastEnum:
    """Tests for ContrastEnum enum."""

    def test_from_str_ce(self):
        """Test ContrastEnum.from_str with 'CE'."""
        from dicom2nii import ContrastEnum

        result = ContrastEnum.from_str("CE")
        assert result == ContrastEnum.CE

    def test_from_str_ne(self):
        """Test ContrastEnum.from_str with 'NE'."""
        from dicom2nii import ContrastEnum

        result = ContrastEnum.from_str("NE")
        assert result == ContrastEnum.NE

    def test_from_str_case_insensitive(self):
        """Test ContrastEnum.from_str is case insensitive."""
        from dicom2nii import ContrastEnum

        assert ContrastEnum.from_str("ce") == ContrastEnum.CE
        assert ContrastEnum.from_str("Ce") == ContrastEnum.CE
        assert ContrastEnum.from_str("ne") == ContrastEnum.NE

    def test_from_str_invalid(self):
        """Test ContrastEnum.from_str raises ValueError for invalid input."""
        from dicom2nii import ContrastEnum

        with pytest.raises(ValueError, match="Unknown contrast type"):
            ContrastEnum.from_str("INVALID")

    def test_str_repr(self):
        """Test __str__ and __repr__ methods."""
        from dicom2nii import ContrastEnum

        assert str(ContrastEnum.CE) == "CE"
        assert str(ContrastEnum.NE) == "NE"
        assert repr(ContrastEnum.CE) == "ContrastEnum.CE"
        assert repr(ContrastEnum.NE) == "ContrastEnum.NE"

    def test_equality(self):
        """Test equality comparison."""
        from dicom2nii import ContrastEnum

        assert ContrastEnum.CE == ContrastEnum.CE
        assert ContrastEnum.NE == ContrastEnum.NE
        assert ContrastEnum.CE != ContrastEnum.NE

    def test_hash(self):
        """Test hash consistency for use in sets/dicts."""
        from dicom2nii import ContrastEnum

        assert hash(ContrastEnum.CE) == hash(ContrastEnum.CE)
        s = {ContrastEnum.CE, ContrastEnum.NE}
        assert len(s) == 2


class TestImageOrientationEnum:
    """Tests for ImageOrientationEnum enum."""

    def test_from_str_basic_orientations(self):
        """Test ImageOrientationEnum.from_str with basic orientations."""
        from dicom2nii import ImageOrientationEnum

        assert ImageOrientationEnum.from_str("AXI") == ImageOrientationEnum.AXI
        assert ImageOrientationEnum.from_str("SAG") == ImageOrientationEnum.SAG
        assert ImageOrientationEnum.from_str("COR") == ImageOrientationEnum.COR

    def test_from_str_reformatted_orientations(self):
        """Test ImageOrientationEnum.from_str with reformatted orientations."""
        from dicom2nii import ImageOrientationEnum

        assert ImageOrientationEnum.from_str("AXIr") == ImageOrientationEnum.AXIr
        assert ImageOrientationEnum.from_str("SAGr") == ImageOrientationEnum.SAGr
        assert ImageOrientationEnum.from_str("CORr") == ImageOrientationEnum.CORr

    def test_from_str_invalid(self):
        """Test ImageOrientationEnum.from_str raises ValueError for invalid input."""
        from dicom2nii import ImageOrientationEnum

        with pytest.raises(ValueError, match="Unknown orientation"):
            ImageOrientationEnum.from_str("INVALID")

    def test_is_reformatted_false(self):
        """Test is_reformatted returns False for original orientations."""
        from dicom2nii import ImageOrientationEnum

        assert not ImageOrientationEnum.AXI.is_reformatted()
        assert not ImageOrientationEnum.SAG.is_reformatted()
        assert not ImageOrientationEnum.COR.is_reformatted()

    def test_is_reformatted_true(self):
        """Test is_reformatted returns True for reformatted orientations."""
        from dicom2nii import ImageOrientationEnum

        assert ImageOrientationEnum.AXIr.is_reformatted()
        assert ImageOrientationEnum.SAGr.is_reformatted()
        assert ImageOrientationEnum.CORr.is_reformatted()

    def test_base_orientation_from_original(self):
        """Test base_orientation returns self for original orientations."""
        from dicom2nii import ImageOrientationEnum

        assert ImageOrientationEnum.AXI.base_orientation() == ImageOrientationEnum.AXI
        assert ImageOrientationEnum.SAG.base_orientation() == ImageOrientationEnum.SAG
        assert ImageOrientationEnum.COR.base_orientation() == ImageOrientationEnum.COR

    def test_base_orientation_from_reformatted(self):
        """Test base_orientation returns original for reformatted orientations."""
        from dicom2nii import ImageOrientationEnum

        assert ImageOrientationEnum.AXIr.base_orientation() == ImageOrientationEnum.AXI
        assert ImageOrientationEnum.SAGr.base_orientation() == ImageOrientationEnum.SAG
        assert ImageOrientationEnum.CORr.base_orientation() == ImageOrientationEnum.COR

    def test_str_repr(self):
        """Test __str__ and __repr__ methods."""
        from dicom2nii import ImageOrientationEnum

        assert str(ImageOrientationEnum.AXI) == "AXI"
        assert str(ImageOrientationEnum.AXIr) == "AXIr"
        assert repr(ImageOrientationEnum.SAG) == "ImageOrientationEnum.SAG"
        assert repr(ImageOrientationEnum.SAGr) == "ImageOrientationEnum.SAGr"

    def test_equality(self):
        """Test equality comparison."""
        from dicom2nii import ImageOrientationEnum

        assert ImageOrientationEnum.AXI == ImageOrientationEnum.AXI
        assert ImageOrientationEnum.AXI != ImageOrientationEnum.AXIr
        assert ImageOrientationEnum.AXI != ImageOrientationEnum.SAG

    def test_hash(self):
        """Test hash consistency for use in sets/dicts."""
        from dicom2nii import ImageOrientationEnum

        all_orientations = {
            ImageOrientationEnum.AXI,
            ImageOrientationEnum.SAG,
            ImageOrientationEnum.COR,
            ImageOrientationEnum.AXIr,
            ImageOrientationEnum.SAGr,
            ImageOrientationEnum.CORr,
        }
        assert len(all_orientations) == 6


class TestEnumInteroperability:
    """Tests for enum interoperability and usage patterns."""

    def test_enums_can_be_used_as_dict_keys(self):
        """Test that all enums can be used as dictionary keys."""
        from dicom2nii import ModalityEnum, ContrastEnum, ImageOrientationEnum

        modality_map = {
            ModalityEnum.CT: "Computed Tomography",
            ModalityEnum.MR: "Magnetic Resonance",
        }
        assert modality_map[ModalityEnum.CT] == "Computed Tomography"

        contrast_map = {
            ContrastEnum.CE: "With Contrast",
            ContrastEnum.NE: "No Contrast",
        }
        assert contrast_map[ContrastEnum.CE] == "With Contrast"

        orientation_map = {
            ImageOrientationEnum.AXI: "Axial",
            ImageOrientationEnum.SAG: "Sagittal",
            ImageOrientationEnum.COR: "Coronal",
        }
        assert orientation_map[ImageOrientationEnum.AXI] == "Axial"

    def test_enums_can_be_stored_in_lists(self):
        """Test that enums can be stored and retrieved from lists."""
        from dicom2nii import ModalityEnum, ImageOrientationEnum

        modalities = [ModalityEnum.CT, ModalityEnum.MR]
        assert ModalityEnum.CT in modalities
        assert len(modalities) == 2

        orientations = [
            ImageOrientationEnum.AXI,
            ImageOrientationEnum.SAG,
            ImageOrientationEnum.COR,
        ]
        assert ImageOrientationEnum.SAG in orientations

    def test_enums_roundtrip_through_string(self):
        """Test that enums can be converted to string and back."""
        from dicom2nii import ModalityEnum, ContrastEnum, ImageOrientationEnum

        # ModalityEnum roundtrip
        for original in [ModalityEnum.CT, ModalityEnum.MR]:
            string_form = str(original)
            restored = ModalityEnum.from_str(string_form)
            assert original == restored

        # ContrastEnum roundtrip
        for original in [ContrastEnum.CE, ContrastEnum.NE]:
            string_form = str(original)
            restored = ContrastEnum.from_str(string_form)
            assert original == restored

        # ImageOrientationEnum roundtrip
        for original in [
            ImageOrientationEnum.AXI,
            ImageOrientationEnum.SAG,
            ImageOrientationEnum.COR,
            ImageOrientationEnum.AXIr,
            ImageOrientationEnum.SAGr,
            ImageOrientationEnum.CORr,
        ]:
            string_form = str(original)
            restored = ImageOrientationEnum.from_str(string_form)
            assert original == restored
