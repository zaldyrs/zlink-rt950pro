import pathlib
import struct
import unittest

from verify_elf import verify

ELF = pathlib.Path(__file__).parent / "target/thumbv7em-none-eabihf/release/zlink-arm-link-smoke"
REFERENCE_ELF = pathlib.Path(__file__).parent / "target/thumbv7em-none-eabihf/release/zlink-reference-layout"
REQUIRES_LINK_ELF = "requires generated ARM link-smoke ELF"
REQUIRES_REFERENCE_ELF = "requires generated ARM reference-layout ELF"


@unittest.skipUnless(ELF.is_file(), REQUIRES_LINK_ELF)
class SyntheticElfTests(unittest.TestCase):
    def setUp(self):
        self.data = ELF.read_bytes()

    def test_real_link_artifact(self):
        self.assertIsNone(verify(self.data))

    def test_wrong_target_and_radio_address_are_rejected(self):
        bad_machine = bytearray(self.data)
        struct.pack_into("<H", bad_machine, 18, 62)
        with self.assertRaises(ValueError):
            verify(bad_machine)
        bad_entry = bytearray(self.data)
        struct.pack_into("<I", bad_entry, 24, 0x08003001)
        with self.assertRaises(ValueError):
            verify(bad_entry)

    def test_truncated_or_corrupt_headers_are_rejected(self):
        for data in (self.data[:20], self.data[:-1], b"not an ELF"):
            with self.subTest(size=len(data)):
                with self.assertRaises((ValueError, struct.error)):
                    verify(data)

    def test_missing_renderer_symbol_is_rejected(self):
        data = self.data.replace(b"render_tile", b"removed_fn_")
        with self.assertRaises(ValueError):
            verify(data)

@unittest.skipUnless(REFERENCE_ELF.is_file(), REQUIRES_REFERENCE_ELF)
class ReferenceLayoutTests(unittest.TestCase):
    def setUp(self):
        from verify_reference_layout import ELF, inspect
        self.inspect = inspect
        self.data = ELF.read_bytes()

    def test_reference_layout(self):
        self.assertIn(b".offline_vectors", self.inspect(self.data))

    def test_correct_model_tag_is_deliberately_rejected(self):
        s = self.inspect(self.data)[b".invalid_tag_a"]
        bad = bytearray(self.data)
        bad[s[4]:s[4]+12] = b"RT-950      "
        with self.assertRaises(ValueError):
            self.inspect(bad)

    def test_bad_reset_vector_rejected(self):
        s = self.inspect(self.data)[b".offline_vectors"]
        bad = bytearray(self.data)
        struct.pack_into("<I", bad, s[4]+4, 0x08000001)
        with self.assertRaises(ValueError):
            self.inspect(bad)

    def load_headers(self):
        phoff=struct.unpack_from("<I",self.data,28)[0]
        phsize,phcount=struct.unpack_from("<HH",self.data,42)
        return [(phoff+i*phsize,struct.unpack_from("<IIIIIIII",self.data,phoff+i*phsize))
                for i in range(phcount) if struct.unpack_from("<I",self.data,phoff+i*phsize)[0]==1]

    def test_reject_code_load_without_execute_permission(self):
        bad=bytearray(self.data)
        code=next(off for off,h in self.load_headers() if h[6]&1)
        struct.pack_into("<I",bad,code+24,4)
        with self.assertRaises(ValueError):self.inspect(bad)

    def test_reject_sections_with_unmapped_or_mismatched_load_offsets(self):
        loads=self.load_headers()
        metadata=next((off,h) for off,h in loads if not h[6]&1)
        code=next((off,h) for off,h in loads if h[6]&1)
        for off,field,value in [(code[0],4,code[1][1]+4),
                                (metadata[0],8,metadata[1][2]+4)]:
            bad=bytearray(self.data);struct.pack_into("<I",bad,off+field,value)
            struct.pack_into("<I",bad,off+28,1)  # exercise mapping independently of alignment
            if field==8:struct.pack_into("<I",bad,off+12,value)
            with self.subTest(field=field),self.assertRaises(ValueError):self.inspect(bad)

    def test_reject_overlapping_load_ranges(self):
        loads=self.load_headers()
        meta_off,meta=next((off,h) for off,h in loads if not h[6]&1)
        _,code=next((off,h) for off,h in loads if h[6]&1)
        size=code[2]-meta[2]+4
        bad=bytearray(self.data);struct.pack_into("<II",bad,meta_off+16,size,size)
        with self.assertRaises(ValueError):self.inspect(bad)

    def test_reject_overlapping_load_file_ranges(self):
        loads=self.load_headers()
        meta_off,_=next((off,h) for off,h in loads if not h[6]&1)
        _,code=next((off,h) for off,h in loads if h[6]&1)
        bad=bytearray(self.data)
        struct.pack_into("<I",bad,meta_off+4,code[1])
        struct.pack_into("<I",bad,meta_off+28,1)
        with self.assertRaises(ValueError):self.inspect(bad)

    def test_reject_executable_metadata_and_invalid_alignment(self):
        meta=next(off for off,h in self.load_headers() if not h[6]&1)
        for field,value in [(24,5),(28,3)]:
            bad=bytearray(self.data);struct.pack_into("<I",bad,meta+field,value)
            with self.subTest(field=field),self.assertRaises(ValueError):self.inspect(bad)


class BootStopBranchTests(unittest.TestCase):
    def test_recognizes_direct_indirect_and_conditional_branches(self):
        from verify_boot_stop import reset_branches
        cases = [
            ("bne.n", "8003100 <candidate_fault_stop>", "bne"),
            ("bhi.n", "8003100 <candidate_fault_stop>", "bhi"),
            ("bl", "8003200 <candidate_dma_isolate>", "bl"),
            ("blx", "r3", "blx"),
            ("bx", "lr", "bx"),
            ("cbz", "r0, 8003100", "cbz"),
            ("tbb", "[r0, r1]", "tbb"),
        ]
        for mnemonic, operand, normalized in cases:
            with self.subTest(mnemonic=mnemonic):
                self.assertEqual(reset_branches(f" 8003000:\t1234 \t{mnemonic} \t{operand}"), [(normalized, operand)])

    def test_rejects_other_control_transfers(self):
        from verify_boot_stop import reset_branches
        for mnemonic, operand in [
            ("mov", "pc, r0"), ("ldr.w", "pc, [r0]"),
            ("pop", "{r4, pc}"), ("ldmia", "r0!, {r4, pc}"),
            ("it", "ne"), ("svc", "0"), ("udf", "0"),
        ]:
            with self.subTest(mnemonic=mnemonic), self.assertRaises(ValueError):
                reset_branches(f" 8003000:\t1234 \t{mnemonic} \t{operand}")

    def test_normal_reset_instructions_are_not_branches(self):
        from verify_boot_stop import reset_branches
        self.assertEqual(reset_branches(
            " 8003000:  4801       ldr r0, [pc, #4]\n"
            " 8003002:  f380 8808  msr MSP, r0\n"
            " 8003006:  f3bf 8f6f  isb sy"
        ), [])


class StacklessTests(unittest.TestCase):
    def test_stack_pointer_aliases_and_exception_instructions_rejected(self):
        from verify_boot_stop import verify_stackless
        for mnemonic, operands in [
            ("mrs", "r0, MSP"), ("msr", "PSP, r0"),
            ("ldr.w", "r0, [r13, #4]"), ("stmdb", "sp!, {r4}"),
            ("push", "{r4}"), ("svc", "0"), ("udf", "0"),
        ]:
            with self.subTest(mnemonic=mnemonic, operands=operands), self.assertRaises(ValueError):
                verify_stackless(f" 8003000:  1234  {mnemonic} {operands}", "test")

    def test_empty_or_unparsed_input_rejected(self):
        from verify_boot_stop import verify_stackless
        with self.assertRaises(ValueError):
            verify_stackless("no instructions", "test")

    def test_normal_stackless_instructions_accepted(self):
        from verify_boot_stop import verify_stackless
        verify_stackless(" 8003000:  4801  ldr r0, [pc, #4]\n"
                         " 8003002:  4770  bx lr", "test")


class StacklessLeafTests(unittest.TestCase):
    def test_local_branch_and_return(self):
        from verify_boot_stop import verify_stackless_leaf
        verify_stackless_leaf(
            " 8003000:  1234  bne.n 8003000 <helper>\n"
            " 8003002:  4770  bx lr", "helper", True)
        verify_stackless_leaf(
            " 8003000:  e7fe  b.n 8003000 <stop>", "stop", False)

    def test_reject_nonlocal_calls_and_returns(self):
        from verify_boot_stop import verify_stackless_leaf
        for instruction in ("bl 8003000 <helper>", "b.n 8004000 <other>",
                            "bx r0", "blx r3", "bhi.n 8003000 <helper>"):
            with self.subTest(instruction=instruction), self.assertRaises(ValueError):
                verify_stackless_leaf(
                    f" 8003000:  1234  {instruction}\n"
                    " 8003002:  4770  bx lr", "helper", True)
        with self.assertRaises(ValueError):
            verify_stackless_leaf(" 8003000:  4770  bx lr", "stop", False)
        with self.assertRaises(ValueError):
            verify_stackless_leaf(" 8003000:  e7fe  b.n 8003000 <helper>", "helper", True)
        with self.assertRaises(ValueError):
            verify_stackless_leaf(" 8003000:  4770  bx lr\n"
                                  " 8003002:  4770  bx lr", "helper", True)


class StackEvidenceTests(unittest.TestCase):
    def test_nested_calls_sum_conservative_allocations(self):
        from stack_evidence import analyze
        functions = {
            0x100: ("root", [(0x100, "push", "{r4, lr}"), (0x102, "sub", "sp, #16"),
                             (0x104, "bl", "200 <child>"), (0x108, "add", "sp, #16"),
                             (0x10a, "pop", "{r4, pc}")]),
            0x200: ("child", [(0x200, "push", "{r4, r5, r6, lr}"),
                              (0x202, "vpush", "{d8-d9}"), (0x206, "vpop", "{d8-d9}"),
                              (0x20a, "pop", "{r4, r5, r6, pc}")]),
        }
        bound, graph = analyze(functions, 0x100)
        self.assertEqual(bound, 56)
        self.assertEqual(graph[-1]["callees"], ["child"])

    def test_unknown_dynamic_stack_and_indirect_calls_are_unresolved(self):
        from stack_evidence import analyze
        for op, args in [("sub", "sp, r0"), ("mov", "sp, r4"), ("blx", "r3"),
                         ("str", "r0, [sp, #-4]!"), ("bl", "200 <missing>")]:
            with self.subTest(op=op, args=args), self.assertRaises(ValueError):
                analyze({0x100: ("root", [(0x100, op, args)])}, 0x100)

    def test_recursive_or_repeated_allocation_rejected(self):
        from stack_evidence import analyze
        for rows in [[(0x100, "bl", "100 <root>")],
                     [(0x100, "push", "{lr}"), (0x102, "b", "100 <root>")]]:
            with self.assertRaises(ValueError):
                analyze({0x100: ("root", rows)}, 0x100)

    def test_untracked_frame_alias_and_cpu_state_do_not_receive_a_bound(self):
        from stack_evidence import analyze
        cases = [
            [("add", "r7, sp, #4"), ("ldr", "r0, [r7, #0]")],
            [("mov", "r7, sp"), ("str", "r1, [r7, #4]")],
            [("str", "r0, [sp, #-4]")],
            [("it", "eq"), ("pusheq", "{r4}")],
            [("itt", "ne"), ("movne", "r0, r1"), ("bl", "200 <child>")],
            [("it", "eq")],
            [("msr", "control, r0")],
            [("cpsie", "i")],
            [("pusheq", "{r4}")],
            [("popne", "{r4, pc}")],
            [("stmdbne", "sp!, {r4}")],
        ]
        for instructions in cases:
            rows = [(0x100 + 2 * i, op, args) for i, (op, args) in enumerate(instructions)]
            with self.subTest(instructions=instructions), self.assertRaises(ValueError):
                analyze({0x100: ("root", rows)}, 0x100)

    def test_unused_frame_alias_and_register_only_it_blocks_are_counted(self):
        from stack_evidence import analyze
        rows = [
            (0x100, "push", "{r4, r7, lr}"),
            (0x102, "add", "r7, sp, #8"),
            (0x104, "itt", "ne"),
            (0x106, "movne", "r0, r1"),
            (0x108, "cmpne", "r0, r2"),
            (0x10a, "pop", "{r4, r7, pc}"),
        ]
        bound, _ = analyze({0x100: ("root", rows)}, 0x100)
        self.assertEqual(bound, 12)

    def test_conventional_frame_load_and_explicit_return_still_supported(self):
        from stack_evidence import analyze
        functions = {0x100: ("root", [
            (0x100, "push", "{r4, lr}"),
            (0x102, "sub", "sp, #16"),
            (0x104, "str", "r0, [sp, #4]"),
            (0x106, "ldr", "r0, [sp, #4]"),
            (0x108, "add", "sp, #16"),
            (0x10a, "pop", "{r4, pc}"),
        ])}
        bound, _ = analyze(functions, 0x100)
        self.assertEqual(bound, 24)

    def test_exception_frame_reference(self):
        from stack_evidence import EXCEPTION_FRAME_BYTES
        self.assertEqual(EXCEPTION_FRAME_BYTES, 32 + 72 + 4)


from test_preflight_decoded import DecodedPreflightTests
from test_preflight_btf import BtfPreflightTests
from test_extract_guarded import GuardedExtractionTests

from test_private_recovery import PrivateRecoveryTests, FreshBundleTests

if __name__ == "__main__":
    unittest.main()
