// Read-only Ghidra Headless script for a bounded desktop host-tool preflight.
// It emits only import-classification fields and never changes the Program.
// @category ZLink

import ghidra.app.script.GhidraScript;

import java.io.File;
import java.io.FileOutputStream;
import java.nio.charset.StandardCharsets;

public class P2RedactedHostTool extends GhidraScript {
    @Override
    protected void run() throws Exception {
        String[] arguments = getScriptArgs();
        if (arguments.length != 2) {
            throw new IllegalArgumentException("expected: <redacted-output.json> <input-role>");
        }
        String role = checkedRole(arguments[1]);
        boolean nonArmProgram = !"ARM".equals(currentProgram.getLanguage().getProcessor().toString());
        String conclusion = nonArmProgram ? "host-tool-imported" : "host-tool-unresolved";
        String limitations = "Import metadata only; it does not establish host-tool purpose, "
            + "package handling, device transport, write capability, radio behavior, or approval.";
        String json = "{\n"
            + "  \"schema\": 1,\n"
            + "  \"question\": \"host-tool-preflight\",\n"
            + "  \"input_role\": \"" + escape(role) + "\",\n"
            + "  \"non_arm_host_program_observed\": \"" + (nonArmProgram ? "yes" : "no") + "\",\n"
            + "  \"conclusion\": \"" + conclusion + "\",\n"
            + "  \"confidence\": \"low\",\n"
            + "  \"independent_reviewer\": \"required\",\n"
            + "  \"what_this_does_not_prove\": \"" + escape(limitations) + "\"\n"
            + "}\n";
        writeRedacted(new File(arguments[0]), json);
        println("Wrote redacted host-tool result only. No architecture name, address, byte, hash, string, or decompilation was emitted.");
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
