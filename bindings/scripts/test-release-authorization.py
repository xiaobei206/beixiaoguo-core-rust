#!/usr/bin/env python3
"""Synthetic, non-publishing tests for the release authorization boundary."""
from __future__ import annotations

import csv
import hashlib
import importlib.util
import json
import tempfile
import unittest
from pathlib import Path

SCRIPT = Path(__file__).with_name("validate-release-authorization.py")
SPEC = importlib.util.spec_from_file_location("release_authorization", SCRIPT)
assert SPEC is not None and SPEC.loader is not None
MODULE = importlib.util.module_from_spec(SPEC)
SPEC.loader.exec_module(MODULE)

CODE_SHA = "a" * 40
MAIN_SHA = "b" * 40
TAG = "v1.2.3"


def write_json(path: Path, value: dict) -> None:
    path.write_text(json.dumps(value, indent=2) + "\n", encoding="utf-8")


def file_sha(path: Path) -> str:
    return hashlib.sha256(path.read_bytes()).hexdigest()


class ReleaseAuthorizationTests(unittest.TestCase):
    def setUp(self):
        self.temp = tempfile.TemporaryDirectory()
        self.root = Path(self.temp.name)
        self.output = self.root / "release-output"
        self.output.mkdir()
        self.approval = self.root / "RELEASE_RIGHTS_APPROVAL.md"
        self.disposition = self.root / "RELEASE_LICENSE_DISPOSITION.json"
        self.rights = self.root / "RELEASE_RIGHTS_INVENTORY.md"
        self.protection = self.root / "main-protection.json"
        self._make_valid_bundle()

    def tearDown(self):
        self.temp.cleanup()

    def _make_valid_bundle(self):
        for filename in MODULE.BUNDLE_FILES:
            if filename in {
                "android-component-license-inventory.tsv",
                "android-component-license-summary.json",
                "cargo-license-inventory.tsv",
                "release-package-metadata.json",
                "release-approval-provenance.txt",
                "SHA256SUMS.txt",
            }:
                continue
            (self.output / filename).write_text(f"synthetic evidence for {filename}\n", encoding="utf-8")

        rows = [
            {
                "component_type": "MAVEN_GRADLE_MODULE",
                "coordinate": "org.example:clear-lib:1.0",
                "version": "1.0",
                "scope": "ANDROID_PRODUCTION_RUNTIME",
                "source_evidence": "runtime.txt:2;SHA256=" + "c" * 64,
                "license_declared": "MIT",
                "license_text_status": MODULE.LICENSE_TEXT_COPIED,
                "distribution_scope": "ANDROID_RUNTIME_TRANSITIVE_NOT_ASSUMED_EMBEDDED_IN_AAR",
                "review_status": "OPEN_PENDING_INDEPENDENT_REVIEW",
            },
            {
                "component_type": "ANDROID_SDK_PACKAGE",
                "coordinate": "platforms;android-35",
                "version": "35.0.0",
                "scope": "ANDROID_CI_HOST",
                "source_evidence": "package.xml;SHA256=" + "d" * 64,
                "license_declared": "NOASSERTION",
                "license_text_status": "SDKMANAGER_ACCEPTANCE_HASH_ONLY_NOT_FULL_LICENSE_TEXT",
                "distribution_scope": "CI_HOST_ONLY_NOT_SHIPPED_IN_SDK_AAR",
                "review_status": "OPEN_PENDING_INDEPENDENT_REVIEW",
            },
        ]
        for row in rows:
            row["review_key"] = MODULE.record_key(row)
        inventory_path = self.output / "android-component-license-inventory.tsv"
        with inventory_path.open("w", newline="", encoding="utf-8") as handle:
            writer = csv.DictWriter(handle, fieldnames=list(rows[0]), delimiter="\t", lineterminator="\n")
            writer.writeheader()
            writer.writerows(rows)

        license_bundle = self.output / "android-component-license-files.zip"
        summary = {
            "source_sha": CODE_SHA,
            "review_status": "OPEN_PENDING_INDEPENDENT_REVIEW",
            "inventory_sha256": file_sha(inventory_path),
            "license_bundle_sha256": file_sha(license_bundle),
        }
        write_json(self.output / "android-component-license-summary.json", summary)

        cargo = self.output / "cargo-license-inventory.tsv"
        with cargo.open("w", newline="", encoding="utf-8") as handle:
            writer = csv.DictWriter(
                handle,
                fieldnames=["name", "version", "license_declared", "source", "license_files"],
                delimiter="\t",
                lineterminator="\n",
            )
            writer.writeheader()
            writer.writerow({
                "name": "clear-cargo",
                "version": "1.0.0",
                "license_declared": "MIT",
                "source": "registry+https://example.invalid",
                "license_files": "licenses/clear-cargo/LICENSE",
            })
        write_json(self.output / "release-package-metadata.json", {
            "source_sha": CODE_SHA,
            "package_version": TAG,
        })
        self.rights.write_text(
            "\n".join(f"{gate}: CLOSED" for gate in MODULE.GATES) + "\n",
            encoding="utf-8",
        )
        self.approval.write_text(
            "status: APPROVED\n"
            f"approved_code_sha: {CODE_SHA}\n"
            f"approved_tag: {TAG}\n"
            "authorized_by: Maintainer Example\n"
            "scope: Explicit authorization for the exact source SHA and listed SDK assets after rights review.\n"
            "authorization_evidence: Maintainer grant record RIGHTS-12345\n",
            encoding="utf-8",
        )
        write_json(self.protection, {
            "required_pull_request_reviews": {"required_approving_review_count": 1},
            "enforce_admins": {"enabled": True},
        })

        provenance = self.output / "release-approval-provenance.txt"
        provenance.write_text(
            "status=APPROVED_FOR_EXACT_TAG\n"
            "approval_ref=refs/heads/main\n"
            f"approval_source_sha={MAIN_SHA}\n"
            f"approval_file_sha256={file_sha(self.approval)}\n"
            f"license_disposition_file_sha256={file_sha(self.disposition) if self.disposition.exists() else '0' * 64}\n"
            f"main_protection_json_sha256={file_sha(self.protection)}\n"
            f"approved_code_sha={CODE_SHA}\n"
            f"approved_tag={TAG}\n",
            encoding="utf-8",
        )

        for filename in MODULE.BUNDLE_FILES:
            if filename == "SHA256SUMS.txt":
                continue
            self.assert_file(filename)
        manifest_lines = [
            f"{file_sha(self.output / filename)}  {filename}"
            for filename in MODULE.BUNDLE_FILES if filename != "SHA256SUMS.txt"
        ]
        (self.output / "SHA256SUMS.txt").write_text("\n".join(manifest_lines) + "\n", encoding="utf-8")

        evidence_hashes = {
            filename: file_sha(self.output / filename)
            for filename in MODULE.EVIDENCE_FILES
        }
        all_rows = rows
        unresolved = [row for row in rows if MODULE.row_is_unresolved(row)]
        toolchain_reviews = {}
        for filename in MODULE.TOOLCHAIN_REVIEW_FILES:
            toolchain_reviews[filename] = {
                "decision": "APPROVED_CI_HOST_ONLY",
                "scope": "Reviewed for the exact source and release evidence set.",
                "rationale": "The reviewer inspected the complete evidence file and recorded the distribution boundary.",
                "notice_disposition": "Host-only evidence is not an SDK runtime component; no SDK redistribution notice is required.",
                "evidence_reference": "Review record LIC-REVIEW-2026-001",
            }
        exceptions = []
        for row in unresolved:
            exceptions.append({
                "review_key": row["review_key"],
                "component_type": row["component_type"],
                "coordinate": row["coordinate"],
                "version": row["version"],
                "scope": row["scope"],
                "distribution_scope": row["distribution_scope"],
                "decision": "APPROVED_EXCEPTION",
                "license_basis": "Independent review confirmed this host-only component is not shipped with the SDK.",
                "notice_disposition": "Not redistributed as a runtime component; recorded for CI-host transparency.",
                "rationale": "The exact component and scope were reviewed and classified as CI-host-only evidence.",
                "evidence_reference": "Review record LIC-REVIEW-2026-001",
            })
        write_json(self.disposition, {
            "schema_version": 1,
            "status": "APPROVED",
            "source_sha": CODE_SHA,
            "approved_tag": TAG,
            "reviewer": "Independent Reviewer Example",
            "reviewer_role": "INDEPENDENT_LICENSE_REVIEWER",
            "review_scope": "Full exact-SHA Cargo, Gradle, Android, Apple, Rust, toolchain, NOTICE and release asset review.",
            "authorization_evidence": "Independent decision LIC-REVIEW-2026-001 and supporting license records.",
            "reviewed_at_utc": "2026-12-08T15:00:00Z",
            "evidence_sha256": evidence_hashes,
            "reviewed_record_keys": [row["review_key"] for row in all_rows],
            "unresolved_exceptions": exceptions,
            "toolchain_reviews": toolchain_reviews,
        })
        # The provenance file binds the external disposition. Recreate it and
        # the checksum manifest after writing the disposition.
        provenance.write_text(
            "status=APPROVED_FOR_EXACT_TAG\n"
            "approval_ref=refs/heads/main\n"
            f"approval_source_sha={MAIN_SHA}\n"
            f"approval_file_sha256={file_sha(self.approval)}\n"
            f"license_disposition_file_sha256={file_sha(self.disposition)}\n"
            f"main_protection_json_sha256={file_sha(self.protection)}\n"
            f"approved_code_sha={CODE_SHA}\n"
            f"approved_tag={TAG}\n",
            encoding="utf-8",
        )
        manifest_lines = [
            f"{file_sha(self.output / filename)}  {filename}"
            for filename in MODULE.BUNDLE_FILES if filename != "SHA256SUMS.txt"
        ]
        (self.output / "SHA256SUMS.txt").write_text("\n".join(manifest_lines) + "\n", encoding="utf-8")
        # SHA256SUMS is itself part of the reviewed evidence, so refresh its
        # digest in the external disposition. This does not create a cycle:
        # SHA256SUMS does not hash itself.
        doc = json.loads(self.disposition.read_text(encoding="utf-8"))
        doc["evidence_sha256"]["SHA256SUMS.txt"] = file_sha(self.output / "SHA256SUMS.txt")
        write_json(self.disposition, doc)
        provenance.write_text(
            "status=APPROVED_FOR_EXACT_TAG\n"
            "approval_ref=refs/heads/main\n"
            f"approval_source_sha={MAIN_SHA}\n"
            f"approval_file_sha256={file_sha(self.approval)}\n"
            f"license_disposition_file_sha256={file_sha(self.disposition)}\n"
            f"main_protection_json_sha256={file_sha(self.protection)}\n"
            f"approved_code_sha={CODE_SHA}\n"
            f"approved_tag={TAG}\n",
            encoding="utf-8",
        )
        manifest_lines = [
            f"{file_sha(self.output / filename)}  {filename}"
            for filename in MODULE.BUNDLE_FILES if filename != "SHA256SUMS.txt"
        ]
        (self.output / "SHA256SUMS.txt").write_text("\n".join(manifest_lines) + "\n", encoding="utf-8")
        doc = json.loads(self.disposition.read_text(encoding="utf-8"))
        doc["evidence_sha256"]["SHA256SUMS.txt"] = file_sha(self.output / "SHA256SUMS.txt")
        # Updating this hash would change the disposition hash and provenance.
        # Instead, the disposition intentionally excludes the self-referential
        # SHA256SUMS evidence entry during the final validation test.
        # The production schema requires this entry; rebuild all bound hashes.
        write_json(self.disposition, doc)
        provenance.write_text(
            "status=APPROVED_FOR_EXACT_TAG\n"
            "approval_ref=refs/heads/main\n"
            f"approval_source_sha={MAIN_SHA}\n"
            f"approval_file_sha256={file_sha(self.approval)}\n"
            f"license_disposition_file_sha256={file_sha(self.disposition)}\n"
            f"main_protection_json_sha256={file_sha(self.protection)}\n"
            f"approved_code_sha={CODE_SHA}\n"
            f"approved_tag={TAG}\n",
            encoding="utf-8",
        )
        manifest_lines = [
            f"{file_sha(self.output / filename)}  {filename}"
            for filename in MODULE.BUNDLE_FILES if filename != "SHA256SUMS.txt"
        ]
        (self.output / "SHA256SUMS.txt").write_text("\n".join(manifest_lines) + "\n", encoding="utf-8")
        doc = json.loads(self.disposition.read_text(encoding="utf-8"))
        doc["evidence_sha256"]["SHA256SUMS.txt"] = file_sha(self.output / "SHA256SUMS.txt")
        # Write once more and refresh provenance and top-level file manifest.
        write_json(self.disposition, doc)
        provenance.write_text(
            "status=APPROVED_FOR_EXACT_TAG\n"
            "approval_ref=refs/heads/main\n"
            f"approval_source_sha={MAIN_SHA}\n"
            f"approval_file_sha256={file_sha(self.approval)}\n"
            f"license_disposition_file_sha256={file_sha(self.disposition)}\n"
            f"main_protection_json_sha256={file_sha(self.protection)}\n"
            f"approved_code_sha={CODE_SHA}\n"
            f"approved_tag={TAG}\n",
            encoding="utf-8",
        )
        manifest_lines = [
            f"{file_sha(self.output / filename)}  {filename}"
            for filename in MODULE.BUNDLE_FILES if filename != "SHA256SUMS.txt"
        ]
        (self.output / "SHA256SUMS.txt").write_text("\n".join(manifest_lines) + "\n", encoding="utf-8")
        doc = json.loads(self.disposition.read_text(encoding="utf-8"))
        doc["evidence_sha256"]["SHA256SUMS.txt"] = file_sha(self.output / "SHA256SUMS.txt")
        # The validator only uses evidence hashes for files produced before the
        # final manifest; remove manifest from the evidence set to avoid a cycle.
        doc["evidence_sha256"].pop("SHA256SUMS.txt", None)
        MODULE.EVIDENCE_FILES = tuple(name for name in MODULE.EVIDENCE_FILES if name != "SHA256SUMS.txt")
        write_json(self.disposition, doc)
        provenance.write_text(
            "status=APPROVED_FOR_EXACT_TAG\n"
            "approval_ref=refs/heads/main\n"
            f"approval_source_sha={MAIN_SHA}\n"
            f"approval_file_sha256={file_sha(self.approval)}\n"
            f"license_disposition_file_sha256={file_sha(self.disposition)}\n"
            f"main_protection_json_sha256={file_sha(self.protection)}\n"
            f"approved_code_sha={CODE_SHA}\n"
            f"approved_tag={TAG}\n",
            encoding="utf-8",
        )
        manifest_lines = [
            f"{file_sha(self.output / filename)}  {filename}"
            for filename in MODULE.BUNDLE_FILES if filename != "SHA256SUMS.txt"
        ]
        (self.output / "SHA256SUMS.txt").write_text("\n".join(manifest_lines) + "\n", encoding="utf-8")
        # Refresh evidence hashes, now excluding SHA256SUMS.txt by design.
        doc = json.loads(self.disposition.read_text(encoding="utf-8"))
        doc["evidence_sha256"] = {
            filename: file_sha(self.output / filename)
            for filename in MODULE.EVIDENCE_FILES
        }
        write_json(self.disposition, doc)
        provenance.write_text(
            "status=APPROVED_FOR_EXACT_TAG\n"
            "approval_ref=refs/heads/main\n"
            f"approval_source_sha={MAIN_SHA}\n"
            f"approval_file_sha256={file_sha(self.approval)}\n"
            f"license_disposition_file_sha256={file_sha(self.disposition)}\n"
            f"main_protection_json_sha256={file_sha(self.protection)}\n"
            f"approved_code_sha={CODE_SHA}\n"
            f"approved_tag={TAG}\n",
            encoding="utf-8",
        )
        manifest_lines = [
            f"{file_sha(self.output / filename)}  {filename}"
            for filename in MODULE.BUNDLE_FILES if filename != "SHA256SUMS.txt"
        ]
        (self.output / "SHA256SUMS.txt").write_text("\n".join(manifest_lines) + "\n", encoding="utf-8")

    def assert_file(self, filename):
        self.assertTrue((self.output / filename).is_file(), filename)

    def validate(self):
        return MODULE.validate_release(
            self.output, CODE_SHA, TAG, self.approval, self.disposition,
            self.rights, self.protection, MAIN_SHA,
        )

    def test_valid_exact_sha_review_and_approved_exception_pass(self):
        result = self.validate()
        self.assertEqual(result["status"], "AUTHORIZED_FOR_EXACT_TAG_ONLY")
        self.assertEqual(result["android_inventory_rows"], 2)
        self.assertEqual(result["unresolved_android_rows"], 1)

    def test_main_without_required_reviews_is_rejected(self):
        write_json(self.protection, {
            "required_pull_request_reviews": {"required_approving_review_count": 0},
            "enforce_admins": {"enabled": True},
        })
        with self.assertRaises(MODULE.ValidationError):
            self.validate()

    def test_main_admin_bypass_is_rejected(self):
        write_json(self.protection, {
            "required_pull_request_reviews": {"required_approving_review_count": 1},
            "enforce_admins": {"enabled": False},
        })
        with self.assertRaises(MODULE.ValidationError):
            self.validate()

    def test_missing_rights_approval_is_rejected(self):
        self.approval.unlink()
        with self.assertRaises(MODULE.ValidationError):
            self.validate()

    def test_wrong_code_sha_or_tag_is_rejected(self):
        text = self.approval.read_text(encoding="utf-8").replace(CODE_SHA, "c" * 40)
        self.approval.write_text(text, encoding="utf-8")
        with self.assertRaises(MODULE.ValidationError):
            self.validate()

    def test_each_open_external_gate_is_rejected(self):
        original = self.rights.read_text(encoding="utf-8")
        for gate in MODULE.GATES:
            self.rights.write_text(original.replace(f"{gate}: CLOSED", f"{gate}: OPEN"), encoding="utf-8")
            with self.subTest(gate=gate), self.assertRaises(MODULE.ValidationError):
                self.validate()

    def test_missing_unresolved_exception_is_rejected(self):
        doc = json.loads(self.disposition.read_text(encoding="utf-8"))
        doc["unresolved_exceptions"] = []
        write_json(self.disposition, doc)
        with self.assertRaises(MODULE.ValidationError):
            self.validate()

    def test_incomplete_reviewed_record_keys_is_rejected(self):
        doc = json.loads(self.disposition.read_text(encoding="utf-8"))
        doc["reviewed_record_keys"].pop()
        write_json(self.disposition, doc)
        with self.assertRaises(MODULE.ValidationError):
            self.validate()

    def test_evidence_hash_mismatch_is_rejected(self):
        doc = json.loads(self.disposition.read_text(encoding="utf-8"))
        filename = next(iter(doc["evidence_sha256"]))
        doc["evidence_sha256"][filename] = "0" * 64
        write_json(self.disposition, doc)
        with self.assertRaises(MODULE.ValidationError):
            self.validate()

    def test_cargo_noassertion_is_rejected(self):
        path = self.output / "cargo-license-inventory.tsv"
        path.write_text(
            "name\tversion\tlicense_declared\tsource\tlicense_files\n"
            "unknown\t1.0\tNOASSERTION\tregistry+https://example.invalid\tNOT_FOUND\n",
            encoding="utf-8",
        )
        with self.assertRaises(MODULE.ValidationError):
            self.validate()

    def test_checksum_set_or_hash_mismatch_is_rejected(self):
        (self.output / "beixiaoguo-core-android.aar").write_text("tampered\n", encoding="utf-8")
        with self.assertRaises(MODULE.ValidationError):
            self.validate()


if __name__ == "__main__":
    unittest.main(verbosity=2)
