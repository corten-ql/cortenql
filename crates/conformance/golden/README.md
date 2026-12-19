# Goldens

What upstream does, as files, so that the tests need no JVM. `ScalarGolden.java` writes `scalars.jsonl` and `CodecGolden.java` writes `codecs.jsonl`. Both call the same functions of the same libraries as upstream, and nothing of Viaduct, which is why they are small.

| File | Needs | Versions used |
| --- | --- | --- |
| `ScalarGolden.java` | `graphql-java`, `graphql-java-extended-scalars`, `java-dataloader`, `reactive-streams`, `jspecify`, `slf4j-api` | graphql-java 26.2, extended scalars 24.1 |
| `CodecGolden.java` | `guava`, `kotlin-stdlib` | Guava 32.1.3, Kotlin 2.3.20 |

The versions are those of `.port/upstream`, whose build downloads them to `~/.gradle/caches/modules-2`. With the jars in `CLASSPATH` and Java 17 or later:

```text
java ScalarGolden.java > scalars.jsonl
java CodecGolden.java > codecs.jsonl
```

The output is the same every time. Do not edit it, and do not write it with the engine.
