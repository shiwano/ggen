package io.github.shiwano.ggen;

import static org.junit.jupiter.api.Assertions.assertEquals;
import static org.junit.jupiter.api.Assertions.assertTrue;

import java.io.ByteArrayOutputStream;
import java.nio.charset.StandardCharsets;
import java.nio.file.Files;
import java.nio.file.Path;
import java.util.ArrayList;
import java.util.List;
import java.util.regex.Matcher;
import java.util.regex.Pattern;
import javax.tools.JavaCompiler;
import javax.tools.ToolProvider;
import org.junit.jupiter.api.Test;
import org.junit.jupiter.api.io.TempDir;

class ReadmeTest {
  @TempDir Path temp;

  /**
   * Compiles each Java block of the READMEs; a block without a class is the body of a method that
   * throws Exception.
   */
  @Test
  void theJavaExamplesOfTheReadmesCompile() throws Exception {
    Pattern block = Pattern.compile("(?ms)^```java\n(.*?)^```$");
    List<String> sources = new ArrayList<>();
    int count = 0;
    for (Path readme : List.of(Support.ROOT.resolve("README.md"), Path.of("README.md"))) {
      Matcher m = block.matcher(Files.readString(readme));
      boolean found = false;
      while (m.find()) {
        found = true;
        String source = m.group(1);
        String name = "Example" + count++;
        if (!source.contains("class ")) {
          source =
              "import io.github.shiwano.ggen.*;\nimport java.nio.file.Path;\n\nclass "
                  + name
                  + " {\n  static void run() throws Exception {\n"
                  + source
                  + "  }\n}\n";
        } else {
          name =
              Pattern.compile("class (\\w+)")
                  .matcher(source)
                  .results()
                  .findFirst()
                  .orElseThrow()
                  .group(1);
        }
        Path file = Files.createDirectories(temp.resolve("src" + count)).resolve(name + ".java");
        Files.writeString(file, source);
        sources.add(file.toString());
      }
      assertTrue(found, readme + " has no Java example");
    }
    JavaCompiler compiler = ToolProvider.getSystemJavaCompiler();
    List<String> args =
        new ArrayList<>(
            List.of(
                "-d",
                temp.resolve("out").toString(),
                "-cp",
                System.getProperty("java.class.path")));
    args.addAll(sources);
    ByteArrayOutputStream errors = new ByteArrayOutputStream();
    int status = compiler.run(null, null, errors, args.toArray(String[]::new));
    assertEquals(0, status, errors.toString(StandardCharsets.UTF_8));
  }
}
