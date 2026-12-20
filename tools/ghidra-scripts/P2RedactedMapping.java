// Read-only Ghidra Headless script for the Z-Link candidate ARM mapping check.
// It emits only classification fields. It never changes the imported program.
// @category ZLink

import ghidra.app.script.GhidraScript;
import ghidra.program.model.address.Address;
import ghidra.program.model.mem.MemoryBlock;

import java.io.File;
import java.io.FileOutputStream;
import java.nio.charset.StandardCharsets;

public class P2RedactedMapping extends GhidraScript {
    @Override
    protected void run() throws Exception {
        String[] arguments = getScriptArgs();
        if (arguments.length != 2) {
            throw new IllegalArgumentException("expected: <redacted-output.json> <input-role>");
        }
        String role = checkedRole(arguments[1]);
        boolean arm = "ARM".equals(currentProgram.getLanguage().getProcessor().toString());
        Address candidateApplicationStart = currentProgram.getAddressFactory().getDefaultAddressSpace().getAddress(0x08003000L);
        MemoryBlock candidateBlock = currentProgram.getMemory().getBlock(candidateApplicationStart);
        boolean executableCandidateWindow = candidateBlock != null && candidateBlock.isExecute();
        String conclusion = arm && executableCandidateWindow ? "mapping-consistent" : "mapping-unresolved";
        String confidence = arm && executableCandidateWindow ? "low" : "low";
        String limitations = "This checks imported-program metadata against a reference candidate only; "
            + "it does not prove the processor, base address, vector validity, unit memory map, bootloader behaviour, or safety.";
        String json = "{\n"
            + "  \"schema\": 1,\n"
            + "  \"question\": \"mapping-preflight\",\n"
            + "  \"input_role\": \"" + escape(role) + "\",\n"
            + "  \"candidate_cortex_processor_observed\": \"" + (arm ? "yes" : "no") + "\",\n"
            + "  \"candidate_application_window_mapped_executable\": \""
            + (executableCandidateWindow ? "yes" : "no") + "\",\n"
            + "  \"conclusion\": \"" + conclusion + "\",\n"
            + "  \"confidence\": \"" + confidence + "\",\n"
            + "  \"what_this_does_not_prove\": \"" + escape(limitations) + "\"\n"
            + "}\n";
        writeRedacted(new File(arguments[0]), json);
        println("Wrote redacted mapping result only. No address, memory-block name, byte, hash, or decompilation was emitted.");
    }

    private String checkedRole(String role) {
        if (role.equals("bootloader") || role.equals("updater") || role.equals("package-parser")
                || role.equals("reader") || role.equals("unknown")) {
            return role;
        }
        throw new IllegalArgumentException("unsupported input role");
    }

    private void writeRedacted(File output, String json) throws Exception {
        File parent = output.getAbsoluteFile().getParentFile();
        if (parent != null && !parent.exists() && !parent.mkdirs()) {
            throw new IllegalStateException("could not create local output directory");
        }
        try (FileOutputStream stream = new FileOutputStream(output, false)) {
            stream.write(json.getBytes(StandardCharsets.UTF_8));
        }
    }

    private String escape(String value) {
        return value.replace("\\", "\\\\").replace("\"", "\\\"");
    }
}
