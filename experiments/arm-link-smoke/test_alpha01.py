import unittest
from alpha01 import package, BLOCK

class GuardedPackage(unittest.TestCase):
    def test_round_trip(self):
        for length in (3*BLOCK, 3*BLOCK+1, 4*BLOCK-1):
            data = bytearray(length)
            data[0], data[BLOCK], data[-1] = 1, 2, 3
            wrapped = package(bytes(data))
            self.assertEqual(wrapped[BLOCK:2*BLOCK], bytes(BLOCK))
            self.assertEqual(wrapped[:BLOCK]+wrapped[2*BLOCK:], data+b"\xff"*((-length)%BLOCK))

    def test_refuse_changed_guards(self):
        for offset in (0x3e0, 0x7e0):
            data = bytearray(3*BLOCK)
            data[offset] = 1
            with self.assertRaises(ValueError):
                package(bytes(data))


class StartupTests(unittest.TestCase):
    def test_vector_and_literal_mutations(self):
        import struct
        from startup_preflight import check_startup
        image = bytearray(0xa00)
        struct.pack_into("<II", image, 0, 0x20018000, 0x08003801)
        for i in range(2,112):
            if i not in (7,8,9,10,13):
                struct.pack_into("<I", image, i*4, 0x080038f7)
        for off, word in [(0x800,0xb672),(0x828,0x4867),(0x82e,0x4867),
                          (0x830,0x4967),(0x840,0x4864),(0x87c,0xe7fe),(0x87e,0xe7fe)]:
            struct.pack_into("<H", image, off, word)
        struct.pack_into("<IIII", image, 0x9c8, 0x20018000, 0xe000ed08, 0x08003000, 0xe000ed88)
        check_startup(image)
        for off in (0,4,8,28,444,0x800,0x828,0x82f,0x87c,0x87e,0x9c8,0x9cc,0x9d0,0x9d4):
            changed = image.copy()
            changed[off] ^= 1
            with self.subTest(offset=off), self.assertRaises(ValueError):
                check_startup(changed)
        with self.assertRaises(ValueError):
            check_startup(image[:0x900])

    def test_reject_drift_and_missing_guards(self):
        import json
        from startup_preflight import compare, BASELINE, FIELDS
        record = json.loads(BASELINE.read_text())
        self.assertTrue(compare(record)["installation_blocked"])
        for key in (*FIELDS, "flash_authorized", "offline_only", "invalid_tags_preserved",
                    "release", "physical_startup"):
            with self.subTest(key=key), self.assertRaises(ValueError):
                compare({**record, key: None})


class DepthTests(unittest.TestCase):
    def model(self, *rows):
        from alpha_depth import depth
        return depth({i*2: (op, args, i*2+2) for i, (op, args) in enumerate(rows)}, 0, {}, set())

    def test_predicated_return_and_callee(self):
        self.assertEqual(self.model(
            ("push", "{r7, lr}"), ("it", "eq"), ("popeq", "{r7, pc}"),
            ("bl", "a"), ("pop", "{r7, pc}"), ("sub", "sp, #16"),
            ("add", "sp, #16"), ("bx", "lr")), (24, True))

    def test_stop_has_no_fallthrough(self):
        self.assertEqual(self.model(("bl", "4"), ("udf", "#0"), ("b", "4")), (0, False))

    def test_invalid_graphs(self):
        for rows in [
            [("bl", "0")], [("blx", "r1")], [("mov", "sp, r1")],
            [("pop", "{pc}")], [("sub", "sp, #8"), ("bx", "lr")],
            [("push", "{lr}"), ("b", "0")], [("push", "{lr}"), ("bl", "4")],
            [("b", "200")], [("tbb", "[pc, r0]")],
            [("mov", "r4, sp"), ("str", "r0, [sp, #-8]!")],
        ]:
            with self.subTest(rows=rows), self.assertRaises(ValueError):
                self.model(*rows)

    def test_no_inferred_watchdog_budget(self):
        from alpha01 import panel_waits
        evidence = panel_waits()
        self.assertEqual(evidence["requested_ticks"], 110400000)
        self.assertIsNone(evidence["watchdog_remaining_us"])
        self.assertIsNone(evidence["actual_clock_hz"])
        self.assertFalse(evidence["timing_qualified"])


    def test_direct_access_widths(self):
        for op, operands, last in [
            ("strb", "r0", 7), ("strh", "r0", 6),
            ("ldr", "r0", 4), ("strd", "r0, r1", 0),
        ]:
            def run(offset):
                return self.model(("sub", "sp, #8"), (op, f"{operands}, [sp, #{offset}]"),
                                  ("add", "sp, #8"), ("bx", "lr"))
            self.assertEqual(run(last), (8, True))
            with self.assertRaises(ValueError):
                run(last+1)
        with self.assertRaises(ValueError):
            self.model(("sub", "sp, #8"), ("add", "r1, sp, #8"),
                       ("add", "sp, #8"), ("bx", "lr"))

    def test_watchdog_read_mutations(self):
        from alpha_observer import audit_reads
        rows = [(0, "push", "{r7, lr}")]
        expected = [0x4002201c, 0x40003004, 0x40003008, 0x4000300c, 0x40021024]
        for addr in expected:
            rows.extend([(0, "movw", f"r0, #{addr & 65535}"),
                         (0, "movt", f"r0, #{addr >> 16}"),
                         (0, "ldr", "r0, [r0, #0]")])
        rows.append((0, "pop", "{r7, pc}"))
        self.assertEqual(audit_reads(rows), list(map(hex, expected)))
        for replacement in [(0, "movw", "r0, #12288"), (0, "str", "r0, [r0, #0]"),
                            (0, "bl", "20"), (0, "movt", "r0, #16384")]:
            with self.assertRaises(ValueError):
                audit_reads(rows[:4]+[replacement]+rows[5:])
        with self.assertRaises(ValueError):
            audit_reads(rows[:4]+rows[5:])
        with self.assertRaises(ValueError):
            audit_reads(rows[:4]+[rows[3]]+rows[4:])

    def test_reviewed_local_ranges(self):
        from alpha_depth import buffer_ranges
        args = [188, 8, 15, 12, 548, 4, 240, 480, 484, 2, 62, 32]
        self.assertEqual(buffer_ranges(*args), {
            "board_table": [8, 188], "scanline": [4, 484], "transfer_buffer": [484, 548]})
        for i, value in [(0,187), (2,16), (3,8), (4,547), (7,481), (8,483), (10,63), (11,33)]:
            bad = args.copy()
            bad[i] = value
            with self.subTest(index=i), self.assertRaises(ValueError):
                buffer_ranges(*bad)


class BudgetTests(unittest.TestCase):
    def test_timing_unknown_and_equal(self):
        from alpha_budget import timing
        self.assertEqual(timing(110400000)["verdict"], "unknown")
        self.assertEqual(timing(110400000, 8000000)["delay_only_us_rounded_up"], 13800000)
        self.assertEqual(timing(110400000, 240000000, 460000)["verdict"], "insufficient")
        self.assertEqual(timing(1, 3, 333333)["verdict"], "insufficient")
        self.assertEqual(timing(1, 3, 333334)["verdict"], "additional_work_unbounded")
        self.assertFalse(timing(1, 3, 9999999)["qualified"])
        for args in [(1, 0), (0, 1), (1, True), (1, 3, -1)]:
            with self.assertRaises(ValueError):
                timing(*args)

    def test_fault_path_mutations(self):
        from alpha_budget import exception_scenarios
        from unittest.mock import patch
        start, stop = 0x80038f6, 0x80039c6
        code = {start: ("cpsid", "i", start+2),
                stop: ("b", "80039c6 <candidate_fault_stop+0xd0>", stop+2)}
        for pc in range(start+2, stop, 2):
            code[pc] = ("mov", "r1, r0", pc+2)
        with patch("alpha_budget.instructions", return_value=code):
            result = exception_scenarios("", 960)
            self.assertEqual(result["two_frame_bytes"], 1176)
            self.assertFalse(result["nesting_limit_verified"])
            for op, args in [("cpsie", "i"), ("mov", "sp, r1"), ("push", "{lr}"),
                             ("bl", "8004912"), ("mov", "pc, r0")]:
                code[start+2] = (op, args, start+4)
                with self.assertRaises(ValueError):
                    exception_scenarios("", 960)
            del code[start+2]
            with self.assertRaises(ValueError):
                exception_scenarios("", 960)

    def test_lcd_work_separate_from_delay(self):
        from alpha_budget import lcd_work
        from pathlib import Path
        work = lcd_work(Path(__file__).resolve().parent)
        self.assertEqual(work["frame_bytes"], 157120)
        self.assertEqual(work["transactions"], 4160)
        self.assertEqual(work["source_guard_iterations"], 15482880)
        self.assertIsNone(work["actual_duration_us"])


class GuardedExportTests(unittest.TestCase):
    def test_export_rejects_wrong_extent_key_and_guards(self):
        from export_guarded_alpha01 import check_bytes
        for offset in (0x3e0, 0x3eb, 1024, 2047, 0xbe0, 0xbeb):
            data = bytearray(23552)
            data[offset] = 1
            with self.subTest(offset=offset), self.assertRaisesRegex(ValueError, "layout|guard changed"):
                check_bytes(bytes(data))
        with self.assertRaisesRegex(ValueError, "layout"):
            check_bytes(bytes(23551))

    def test_export_rejects_unreviewed_payload(self):
        from export_guarded_alpha01 import check_bytes
        with self.assertRaisesRegex(ValueError, "digest mismatch"):
            check_bytes(bytes(23552))


class CableStackTests(unittest.TestCase):
    def test_relocated_fault_stop_in_nested_call(self):
        from alpha_depth import depth
        code = {0: ("bl", "4", 2), 2: ("bx", "lr", 4),
                4: ("push", "{r7, lr}", 6), 6: ("b", "a", 8),
                10: ("cpsid", "i", 12)}
        self.assertEqual(depth(code, 0, {}, set(), fault_pc=10), (8, False))
        with self.assertRaises(ValueError):
            depth(code, 0, {}, set(), fault_pc=12)
