// Read-only Ghidra Headless script for the bounded Z-Link P2 G-01 worksheet.
// It never alters the loaded Program.  It only reads operator-applied local
// function tags and writes a redacted JSON conclusion outside the project.
// @category ZLink

import ghidra.app.script.GhidraScript;
import ghidra.program.model.listing.Function;
import ghidra.program.model.listing.FunctionIterator;
import ghidra.program.model.listing.FunctionTag;
import ghidra.program.model.listing.FunctionManager;
import ghidra.util.task.TaskMonitor;

import java.io.File;
import java.io.FileOutputStream;
import java.nio.charset.StandardCharsets;
import java.util.ArrayDeque;
import java.util.LinkedHashSet;
import java.util.Set;

public class P2RedactedG01 extends GhidraScript {
    private static final String PARSER = "ZLINK_P2_G01_PARSER";
    private static final String WRITE_CAPABLE = "ZLINK_P2_G01_WRITE_CAPABLE";
    private static final String VALIDATION_LENGTH = "ZLINK_P2_G01_VALIDATION_LENGTH";
    private static final String VALIDATION_TARGET = "ZLINK_P2_G01_VALIDATION_TARGET_MODEL";
    private static final String VALIDATION_INTEGRITY = "ZLINK_P2_G01_VALIDATION_INTEGRITY";
    private static final String VALIDATION_OTHER = "ZLINK_P2_G01_VALIDATION_OTHER";

    @Override
    protected void run() throws Exception {
        String[] arguments = getScriptArgs();
        if (arguments.length != 2) {
            throw new IllegalArgumentException("expected: <redacted-output.json> <input-role>");
        }
        String role = checkedRole(arguments[1]);
        Set<Function> parsers = functionsWithTag(PARSER);
        Set<Function> writers = functionsWithTag(WRITE_CAPABLE);
        boolean annotatedScope = !parsers.isEmpty() && !writers.isEmpty();
        boolean reachesWriter = annotatedScope && reachesAny(parsers, writers, monitor);

        String path = annotatedScope ? (reachesWriter ? "yes" : "no") : "unresolved";
        String conclusion;
        String confidence;
        if (!annotatedScope) {
            conclusion = "unresolved";
            confidence = "low";
        } else if (reachesWriter) {
            conclusion = "write-capable";
            confidence = "medium";
        } else {
            conclusion = "no static path found";
            confidence = "low";
        }

        Set<String> categories = validationCategories(annotatedScope);
        String limitations = "Static tags and direct call references only; indirect control flow, "
            + "unrecognised routines, base-address assumptions, radio behaviour, and approval are unresolved.";
        String json = "{\n"
            + "  \"schema\": 1,\n"
            + "  \"question\": \"G-01\",\n"
            + "  \"input_role\": \"" + escape(role) + "\",\n"
            + "  \"provenance_and_analysis_right_checked\": \"operator-local\",\n"
            + "  \"architecture_base_justification\": \"operator-local\",\n"
            + "  \"parser_to_write_capable_path_observed\": \"" + path + "\",\n"
            + "  \"validation_condition_categories_observed\": " + jsonArray(categories) + ",\n"
            + "  \"conclusion\": \"" + conclusion + "\",\n"
            + "  \"confidence\": \"" + confidence + "\",\n"
            + "  \"independent_reviewer\": \"required\",\n"
            + "  \"what_this_does_not_prove\": \"" + escape(limitations) + "\"\n"
            + "}\n";
        writeRedacted(new File(arguments[0]), json);
        println("Wrote redacted G-01 result only. No addresses, names, bytes, hashes, or decompilation were emitted.");
    }

    private String checkedRole(String role) {
        if (role.equals("bootloader") || role.equals("updater") || role.equals("package-parser")
                || role.equals("reader") || role.equals("unknown")) {
            return role;
        }
        throw new IllegalArgumentException("unsupported input role");
    }

    private Set<Function> functionsWithTag(String wantedTag) {
        Set<Function> result = new LinkedHashSet<Function>();
        FunctionManager manager = currentProgram.getFunctionManager();
        FunctionIterator iterator = manager.getFunctions(true);
        while (iterator.hasNext()) {
            monitor.checkCancelled();
            Function function = iterator.next();
            for (FunctionTag tag : function.getTags()) {
                if (wantedTag.equals(tag.getName())) {
                    result.add(function);
                    break;
                }
            }
        }
        return result;
    }

    private boolean reachesAny(Set<Function> sources, Set<Function> targets, TaskMonitor taskMonitor) throws Exception {
        ArrayDeque<Function> pending = new ArrayDeque<Function>(sources);
        Set<Function> visited = new LinkedHashSet<Function>(sources);
        while (!pending.isEmpty()) {
            taskMonitor.checkCancelled();
            Function current = pending.removeFirst();
            if (targets.contains(current)) {
                return true;
            }
            for (Function callee : current.getCalledFunctions(taskMonitor)) {
                if (targets.contains(callee)) {
                    return true;
                }
                if (visited.add(callee)) {
                    pending.addLast(callee);
                }
            }
        }
        return false;
    }

    private Set<String> validationCategories(boolean annotatedScope) {
        Set<String> result = new LinkedHashSet<String>();
        if (!annotatedScope) {
            result.add("unresolved");
            return result;
        }
        if (!functionsWithTag(VALIDATION_LENGTH).isEmpty()) {
            result.add("length");
        }
        if (!functionsWithTag(VALIDATION_TARGET).isEmpty()) {
            result.add("target-model");
        }
        if (!functionsWithTag(VALIDATION_INTEGRITY).isEmpty()) {
            result.add("integrity");
        }
        if (!functionsWithTag(VALIDATION_OTHER).isEmpty()) {
            result.add("other");
        }
        if (result.isEmpty()) {
            result.add("none");
        }
        return result;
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

    private String jsonArray(Set<String> values) {
        StringBuilder builder = new StringBuilder("[");
        boolean first = true;
        for (String value : values) {
            if (!first) {
                builder.append(", ");
            }
            builder.append("\"").append(escape(value)).append("\"");
            first = false;
        }
        return builder.append("]").toString();
    }

    private String escape(String value) {
        return value.replace("\\", "\\\\").replace("\"", "\\\"");
    }
}
