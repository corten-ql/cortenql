@file:OptIn(viaduct.apiannotations.InternalApi::class, viaduct.apiannotations.ExperimentalApi::class, viaduct.apiannotations.VisibleForTest::class)

package viaduct.tenant.parity

import com.fasterxml.jackson.databind.JsonNode
import com.fasterxml.jackson.databind.ObjectMapper
import com.fasterxml.jackson.databind.node.ObjectNode
import java.io.File
import java.util.concurrent.ConcurrentHashMap
import java.util.concurrent.ConcurrentLinkedQueue
import java.util.concurrent.atomic.AtomicInteger
import kotlinx.coroutines.flow.map
import kotlinx.coroutines.flow.toList
import kotlinx.coroutines.future.await
import kotlinx.coroutines.runBlocking
import kotlinx.coroutines.withTimeout
import org.junit.jupiter.api.Test
import viaduct.api.FieldValue
import viaduct.api.context.ExecutionContext
import viaduct.api.documents.FragmentFromAnnotation
import viaduct.api.documents.GraphQLFragment
import viaduct.api.globalid.GlobalID
import viaduct.service.SchemaScopeInfo
import viaduct.service.api.ExecutionInput
import viaduct.service.api.SchemaId
import viaduct.service.api.spi.FlagManager

// The Kotlin side of the parity app. The Rust side in `src/` has the same resolvers under the same names.

/** What belongs to one request. */
class Request(val viewer: String?, runsAgain: Boolean) {
    /** Without running again, a selective resolver has to give everything at once. */
    val isComplete = !runsAgain

    val counter = AtomicInteger()

    /** The names that `Mutation.rename` changed. */
    val names = ConcurrentHashMap<String, String>()

    /** The calls of resolvers. */
    val log = ConcurrentLinkedQueue<String>()
}

internal val ExecutionContext.req get() = requestContext as Request

internal fun ExecutionContext.log(text: String) {
    req.log.add(text)
}

internal fun number(id: String): Int = id.drop(1).toIntOrNull() ?: -1

internal fun show(value: Any?): String = when (value) {
    null -> "null"
    is GlobalID<*> -> value.type.name + ":" + value.internalID
    is List<*> -> value.joinToString(",", "[", "]") { show(it) }
    else -> value.toString()
}

/** A failure of one item is not one of the others. */
internal suspend fun <C, T> List<C>.each(block: suspend (C) -> FieldValue<T>): List<FieldValue<T>> =
    map {
        try {
            block(it)
        } catch (e: Exception) {
            FieldValue.ofError(e)
        }
    }

@GraphQLFragment("fragment AuthorName on Author { id name }")
object AuthorNameFragment : FragmentFromAnnotation<Author>()

@GraphQLFragment("fragment AuthorCard on Author { ...AuthorName born displayName(title: \"Prof\") }")
object AuthorCardFragment : FragmentFromAnnotation<Author>()

/** The app with one setting of selective resolvers. */
private class App(private val runsAgain: Boolean) : ParityContractTest() {
    private val public = setOf("public")

    init {
        initViaductBuilder()
        withScopedSchemas(listOf(SchemaScopeInfo.Base, SchemaScopeInfo.Scoped("PUBLIC", public)))
        withViaductBuilder {
            withCheckerExecutorFactoryCreator { Checks }
            withFlagManager(
                object : FlagManager {
                    override fun isEnabled(flag: FlagManager.Flag) = flag == FlagManager.Flags.ENABLE_MAT_RESOLUTION && runsAgain
                }
            )
        }
        tryBuildViaductService()
    }

    /** What the Rust side has as `App::answer`. */
    fun answer(line: JsonNode, variables: Map<String, Any?>): Map<String, Any?> {
        val request = Request(line["viewer"]?.textValue(), runsAgain)
        val input = ExecutionInput.create(line["query"].textValue(), line["operationName"]?.textValue(), variables, request)
        val schema = if (line["schema"]?.textValue() == "PUBLIC") SchemaId.Scoped("PUBLIC", public) else SchemaId.Base
        val answer = try {
            runBlocking {
                withTimeout(10_000) {
                    if (line["defer"]?.booleanValue() == true) {
                        return@withTimeout mapOf("payloads" to viaductService.reactiveExecute(input, schema).map { it.toSpecification() }.toList())
                    }
                    mapOf("response" to viaductService.executeAsync(input, schema).await().toSpecification())
                }
            }
        } catch (e: Throwable) {
            mapOf("failure" to e.toString())
        }
        return answer + mapOf("log" to request.log.toList())
    }
}

/** Adds the answers of Viaduct to a file of requests. */
class ParityTest {
    @Test
    fun answer() {
        val file = File(System.getenv("PARITY_REQUESTS") ?: return)
        val json = ObjectMapper()
        val apps = listOf(false, true).associateWith { App(runsAgain = it) }
        val lines = file.readLines().map { line ->
            val request = json.readTree(line) as ObjectNode
            @Suppress("UNCHECKED_CAST")
            val variables = json.convertValue(request["variables"], Map::class.java) as Map<String, Any?>
            val answer = apps.getValue(request["runs_again"]?.booleanValue() == true).answer(request, variables)
            json.writeValueAsString(request.putPOJO("answer", answer))
        }
        file.writeText(lines.joinToString("\n", postfix = "\n"))
    }
}
