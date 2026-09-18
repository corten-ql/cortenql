import java.io.*;
import java.nio.charset.StandardCharsets;
import java.nio.file.*;
import java.util.*;
import org.jetbrains.kotlin.cli.jvm.compiler.*;
import org.jetbrains.kotlin.cli.common.messages.MessageCollector;
import org.jetbrains.kotlin.config.*;
import org.jetbrains.kotlin.com.intellij.openapi.util.Disposer;
import org.jetbrains.kotlin.com.intellij.psi.*;
import org.jetbrains.kotlin.psi.*;

// Extract syntax only. No Gradle, annotation processors or user code are executed.
public class KotlinTree {
    static final StringBuilder row = new StringBuilder();
    static void quote(String s) {
        row.append('"');
        if (s != null) for (int i=0;i<s.length();i++) {
            char c=s.charAt(i);
            if(c=='\\'||c=='"') row.append('\\').append(c);
            else if(c<32) row.append(String.format("\\u%04x",(int)c));
            else row.append(c);
        }
        row.append('"');
    }
    static void node(PsiElement p) {
        row.append('[');
        quote(p.getClass().getSimpleName());
        var range=p.getTextRange();
        row.append(',').append(range.getStartOffset()).append(',').append(range.getEndOffset()).append(',');
        quote(p instanceof KtNamedDeclaration n ? n.getName() : "");
        row.append(','); quote(p instanceof KtCallableDeclaration c && c.getTypeReference()!=null
            ? c.getTypeReference().getText() : "");
        row.append(','); quote(p instanceof KtCallableDeclaration c && c.getReceiverTypeReference()!=null
            ? c.getReceiverTypeReference().getText() : "");
        for(PsiElement child=p.getFirstChild();child!=null;child=child.getNextSibling()){
            if(child instanceof KtElement || child instanceof PsiErrorElement) {
                row.append(',');
                node(child);
            }
        }
        row.append(']');
    }
    public static void main(String[] a) throws Exception {
        var disposable=Disposer.newDisposable();
        try {
            var config=new CompilerConfiguration();
            config.put(CommonConfigurationKeys.MODULE_NAME,"viaduct_syntax");
            config.put(CommonConfigurationKeys.MESSAGE_COLLECTOR_KEY,MessageCollector.Companion.getNONE());
            var env=KotlinCoreEnvironment.createForProduction(disposable,config,EnvironmentConfigFiles.JVM_CONFIG_FILES);
            var factory=new KtPsiFactory(env.getProject(),false);
            try(var out=Files.newBufferedWriter(Path.of(a[2]),StandardCharsets.UTF_8)) {
                for(String f:Files.readAllLines(Path.of(a[1]),StandardCharsets.UTF_8)){
                    var path=Path.of(a[0]).resolve(f);
                    String code=Files.readString(path).replace("\r\n","\n").replace('\r','\n');
                    row.setLength(0);
                    try {
                        var file=factory.createFile(path.getFileName().toString(),code);
                        node(file);
                    } catch(RuntimeException | StackOverflowError e) {
                        row.setLength(0);
                        row.append("[\"ParseFailure\",0,0,");
                        quote(e.toString());
                        row.append(",\"\",\"\"]");
                    }
                    out.write(row.toString());
                    out.newLine();
                }
            }
        } finally { Disposer.dispose(disposable); }
    }
}
