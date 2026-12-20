@file:OptIn(viaduct.apiannotations.InternalApi::class, viaduct.apiannotations.VisibleForTest::class)

package viaduct.engine.runtime.execution

import com.fasterxml.jackson.databind.DeserializationFeature
import com.fasterxml.jackson.databind.JsonNode
import com.fasterxml.jackson.databind.ObjectMapper
import graphql.schema.GraphQLObjectType
import graphql.schema.idl.RuntimeWiring
import graphql.schema.idl.SchemaGenerator
import graphql.schema.idl.SchemaParser
import java.io.File
import java.math.BigDecimal
import java.security.MessageDigest
import java.time.OffsetDateTime
import java.time.OffsetTime
import java.time.format.DateTimeFormatter
import java.util.concurrent.ConcurrentLinkedQueue
import kotlin.concurrent.thread
import kotlinx.coroutines.delay
import kotlinx.coroutines.future.await
import kotlinx.coroutines.runBlocking
import org.junit.jupiter.api.Test
import viaduct.engine.ViaductWiringFactory
import viaduct.engine.api.CheckerResult
import viaduct.engine.api.CheckerResultContext
import viaduct.engine.api.EngineExecutionContext
import viaduct.engine.api.EngineObjectData
import viaduct.engine.api.EngineSchema
import viaduct.engine.api.EngineSelectionSet
import viaduct.engine.api.ExecutionInput
import viaduct.engine.api.FromArgumentVariable
import viaduct.engine.api.FromObjectFieldVariable
import viaduct.engine.api.RequiredSelectionSet
import viaduct.engine.api.ResolverMetadata
import viaduct.engine.api.VariablesResolver
import viaduct.engine.api.instrumentation.resolver.ResolverInstrumentationContext
import viaduct.engine.api.invocationContextFor
import viaduct.engine.api.mocks.EngineTestModule
import viaduct.engine.api.mocks.runFeatureTest
import viaduct.engine.api.select.SelectionsParser
import viaduct.engine.api.spi.CheckerExecutor
import viaduct.engine.api.spi.FieldResolverExecutor
import viaduct.engine.api.spi.NodeResolverExecutor
import viaduct.graphql.utils.DefaultSchemaFactory

private const val REFERENCE = "the_"
private val json = ObjectMapper().enable(DeserializationFeature.USE_BIG_DECIMAL_FOR_FLOATS)

/**
 * Answers the requests of `tests/jvm_golden.rs` with the Kotlin engine. `engine.sh` runs it. It plays the resolvers
 * as `src/adapter.rs` does, and `crates/conformance_model/src/behaviour.rs` says what they give.
 */
class EngineGolden {
    @Test
    fun write() {
        File(System.getenv("CONFORMANCE_ANSWERS")).printWriter().use { out ->
            File(System.getenv("CONFORMANCE_REQUESTS")).forEachLine { line ->
                val request = json.readTree(line)
                val answer = json.writeValueAsString(answer(request).toSortedMap())
                out.println("""{"name":${request["name"]},"answer":$answer,"case":${line.substringAfter("\"case\":")}""")
            }
        }
    }

    private fun answer(request: JsonNode): Map<String, Any?> {
        val calls = ConcurrentLinkedQueue<String>()
        var answer: Map<String, Any?> = mapOf("hangs" to true)
        // A thread that is busy without end cannot be stopped, only left behind.
        thread(isDaemon = true) {
            answer = try {
                PlayedCase(request, calls).run()
            } catch (e: Throwable) {
                mapOf("failure" to "${e.javaClass.simpleName}: ${e.message}")
            }
        }.join(15_000)
        return answer + ("calls" to calls.toSortedSet())
    }
}

private class PlayedCase(val request: JsonNode, val calls: ConcurrentLinkedQueue<String>) {
    val case: JsonNode = request["case"]
    val schema = schemaOf(request["sdl"].asText())
    val nodes = list(case["nodes"]).associateBy { it["type_name"].asText() }
    val resolvers = list(case["resolvers"]).associateBy { it["coordinate"].asText() }
    val objects = list(case["world"]["objects"])
    val isByReference = case["is_by_reference"]?.asBoolean() ?: false

    fun run(): Map<String, Any?> {
        val types = list(case["schema"]["types"]).filter { it["kind"].has("Object") }
        val fields = types.flatMap { type ->
            val name = type["name"].asText()
            list(type["kind"]["Object"]["fields"]).map { name to it["name"].asText() }
        }.filter { (type, field) -> hasResolver(type, field) }.map { it to Field(it.first, it.second) }
        val references = types.map { it["name"].asText() }.filter { isByReference }
            .map { ("Query" to REFERENCE + it) to Referred(it) }
        val checkers = list(case["checkers"]).associate { it["on"].asText() to Checker(it) }
        val module = EngineTestModule(
            fullSchema = schema,
            fieldResolverExecutors = fields + references,
            nodeResolverExecutors = nodes.map { (type, spec) -> type to Node(spec) },
            checkerExecutors = checkers.filterKeys { "." in it }.mapKeys { (on, _) -> on.substringBefore(".") to on.substringAfter(".") },
            typeCheckerExecutors = checkers.filterKeys { "." !in it },
        )
        var answer: Map<String, Any?> = emptyMap()
        module.runFeatureTest(withoutDefaultQueryNodeResolvers = true) {
            val input = ExecutionInput(
                operationText = request["document"].asText(),
                operationName = case["operation"]["operation_name"]?.asText(),
                variables = objectOf(case["variables"]),
                requestContext = Any(),
            )
            // `StandardViaduct.execute` does the same.
            val result = runBlocking {
                DefaultCoroutineInterop.enterThreadLocalCoroutineContext(coroutineContext) { engine.execute(input, false) }.await()
            }
            answer = mapOf("response" to result.toSpecification())
        }
        return answer
    }

    fun hasResolver(type: String, field: String) = type == "Query" || type == "Mutation" || "$type.$field" in resolvers

    fun start(coordinate: String, arguments: Map<String, Any?>) {
        calls.add(coordinate + canonical(arguments))
    }

    // ------------------------------------------------------------------------------ what resolvers give

    fun world(type: String, id: String) = objects.find { it["id"]["type"].asText() == type && it["id"]["id"].asText() == id }

    fun produce(behaviour: JsonNode, source: JsonNode?, field: String): JsonNode {
        val world = source?.get("fields")?.get(field) ?: json.valueToTree("Null")
        return when {
            behaviour.has("Fail") -> throw IllegalStateException("requested failure: " + behaviour["Fail"].asText())
            behaviour.has("NullItem") -> replace(world, list(behaviour["NullItem"]).map { it.asInt() }, json.valueToTree("Null"))
            behaviour.has("Raw") -> replace(world, list(behaviour["Raw"]["at"]).map { it.asInt() }, behaviour["Raw"]["value"])
            behaviour.asText() == "Null" -> json.valueToTree("Null")
            else -> world
        }
    }

    private fun replace(value: JsonNode, at: List<Int>, by: JsonNode): JsonNode {
        if (at.isEmpty()) return by
        val items = value["List"]?.toList() ?: return value
        if (at[0] >= items.size) return value
        val replaced = items.mapIndexed { i, item -> if (i == at[0]) replace(item, at.drop(1), by) else item }
        return json.valueToTree(mapOf("List" to replaced))
    }

    fun toEngine(value: JsonNode, context: EngineExecutionContext, selected: EngineSelectionSet?): Any? = when {
        value.has("Scalar") -> json.treeToValue(value["Scalar"], Any::class.java)
        value.has("List") -> value["List"].map { toEngine(it, context, selected) }
        value.has("Object") -> {
            val (type, id) = value["Object"]["type"].asText() to value["Object"]["id"].asText()
            when {
                type in nodes -> context.createNodeReference(id, schema.schema.getObjectType(type))
                isByReference && selected == null ->
                    context.createRootFieldReference(listOf(REFERENCE + type), schema.schema.getObjectType(type), mapOf("id" to id))
                else -> WorldObject(type, id, context, selected)
            }
        }
        else -> null
    }

    inner class WorldObject(
        private val name: String,
        private val id: String,
        private val context: EngineExecutionContext,
        private val selected: EngineSelectionSet?,
    ) : EngineObjectData.Sync {
        override val type: GraphQLObjectType = schema.schema.getObjectType(name)

        override fun isPresent(selection: String) =
            type.getFieldDefinition(selection) != null && !hasResolver(name, selection) && selected?.containsField(name, selection) != false

        override fun getSelections() = type.fieldDefinitions.map { it.name }.filter(::isPresent)

        override fun get(selection: String): Any? {
            check(isPresent(selection)) { "$name#$id.$selection is not set" }
            val spec = list(case["data"]).find {
                it["object"]["type"].asText() == name && it["object"]["id"].asText() == id && it["field"].asText() == selection
            }
            val value = produce(spec?.get("result") ?: json.valueToTree("World"), world(name, id), selection)
            val isComposite = graphql.schema.GraphQLTypeUtil.unwrapAll(type.getFieldDefinition(selection).type) is graphql.schema.GraphQLCompositeType
            return toEngine(value, context, selected?.takeIf { isComposite }?.selectionSetForField(name, selection))
        }

        override fun getOrNull(selection: String) = if (isPresent(selection)) get(selection) else null

        override suspend fun fetch(selection: String) = get(selection)

        override suspend fun fetchOrNull(selection: String) = getOrNull(selection)

        override suspend fun fetchSelections() = getSelections()
    }

    // ------------------------------------------------------------------------------------- the executors

    fun required(type: String, text: String?, other: String?, isQuery: Boolean, variables: JsonNode?, forChecker: Boolean): RequiredSelectionSet? {
        if (text == null) return null
        val (own, of) = SelectionsParser.parse(if (isQuery) "Query" else type, text) to
            other?.let { SelectionsParser.parse(if (isQuery) type else "Query", it) }
        val sources = list(variables).map {
            val (name, from) = it["name"].asText() to it["from"]
            from["Argument"]?.let { path -> FromArgumentVariable(name, path.asText()) } ?: FromObjectFieldVariable(name, from["Object"].asText())
        }
        val resolvers = VariablesResolver.fromSelectionSetVariables(if (isQuery) of else own, if (isQuery) own else of, sources, forChecker)
        return RequiredSelectionSet(own, resolvers, forChecker)
    }

    abstract inner class Executor : FieldResolverExecutor {
        override val objectSelectionSet: RequiredSelectionSet? = null
        override val querySelectionSet: RequiredSelectionSet? = null
        override val isSelective = false
        override val isBatching = false
        override val metadata = ResolverMetadata.forMock("conformance")

        abstract suspend fun resolve(selector: FieldResolverExecutor.Selector, context: EngineExecutionContext): Any?

        override suspend fun batchResolve(
            selectors: List<FieldResolverExecutor.Selector>,
            context: EngineExecutionContext,
            instrumentationContext: ResolverInstrumentationContext?,
        ) = selectors.associateWith { runCatching { resolve(it, context.invocationContextFor(it)) } }
    }

    inner class Referred(private val type: String) : Executor() {
        override val resolverId = type

        override suspend fun resolve(selector: FieldResolverExecutor.Selector, context: EngineExecutionContext) =
            WorldObject(type, selector.arguments["id"] as String, context, null)
    }

    inner class Field(private val type: String, private val field: String) : Executor() {
        override val resolverId = "$type.$field"
        private val spec = resolvers[resolverId]
        private val texts = request["required"][resolverId]
        private val objectText = texts?.get("object")?.asText()
        private val queryText = texts?.get("query")?.asText()
        private val variables = spec?.get("requires")?.get("variables")
        private val isSubquery = type == "Mutation"
        override val objectSelectionSet = required(type, objectText, queryText, false, variables, false)
        override val querySelectionSet = if (isSubquery) null else required(type, queryText, objectText, true, variables, false)
        override val isSelective = spec?.get("is_selective")?.asBoolean() ?: false
        override val isBatching = spec?.get("is_batching")?.asBoolean() ?: false

        override suspend fun resolve(selector: FieldResolverExecutor.Selector, context: EngineExecutionContext): Any? {
            start(resolverId, selector.arguments)
            val read = mutableMapOf<String, Any?>()
            if (objectText != null) read["object"] = readAll(selector.syncObjectValueGetter())
            if (queryText != null && !isSubquery) read["query"] = readAll(selector.syncQueryValueGetter())
            if (queryText != null && isSubquery) {
                val values = list(variables).associate { it["name"].asText() to selector.arguments[it["from"]["Argument"].asText()] }
                read["query"] = readAll(context.resolveSelectionSet(context.engineSelectionSetFactory.engineSelectionSet("Query", queryText, values)))
            }
            val behaviour = spec?.get("result") ?: json.valueToTree("World")
            val hash = hash(resolverId, selector.arguments, read)
            if (behaviour.asText() == "Digest") return resolverId + "#" + hash.take(8).joinToString("") { "%02x".format(it) }
            waitFor(spec)
            val sources = objects.filter { it["id"]["type"].asText() == type }
            val source = sources.getOrNull(if (read.isEmpty() || sources.isEmpty()) 0 else (hash[0].toInt() and 0xff) % sources.size)
            return toEngine(produce(behaviour, source, field), context, selector.selections.takeIf { isSelective })
        }
    }

    inner class Node(private val spec: JsonNode) : NodeResolverExecutor {
        override val typeName: String = spec["type_name"].asText()
        override val isSelective = spec["is_selective"]?.asBoolean() ?: false
        override val isBatching = spec["is_batching"]?.asBoolean() ?: false
        override val metadata = ResolverMetadata.forMock("conformance")

        override suspend fun resolve(
            selectors: List<NodeResolverExecutor.Selector>,
            context: EngineExecutionContext,
            instrumentationContext: ResolverInstrumentationContext?,
        ): Map<NodeResolverExecutor.Selector, Result<EngineObjectData>> = selectors.associateWith {
            runCatching {
                start(typeName, mapOf("id" to it.id))
                waitFor(spec)
                check(list(spec["missing"]).none { id -> id.asText() == it.id }) { "requested failure: there is no $typeName#${it.id}" }
                WorldObject(typeName, it.id, context.invocationContextFor(it), it.selections.takeIf { isSelective })
            }
        }
    }

    inner class Checker(private val spec: JsonNode) : CheckerExecutor {
        private val on = spec["on"].asText()
        private val text = request["required"]["check $on"]?.get("object")?.asText()
        override val requiredSelectionSets =
            required(on.substringBefore("."), text, null, false, spec["requires"]?.get("variables"), true)?.let { mapOf("object" to it) }.orEmpty()

        override suspend fun execute(
            arguments: Map<String, Any?>,
            objectDataMap: Map<String, EngineObjectData.Sync>,
            context: EngineExecutionContext,
            checkerType: CheckerExecutor.CheckerType,
        ): CheckerResult {
            start("check $on", arguments)
            waitFor(spec)
            val read = objectDataMap.mapValues { readAll(it.value) }
            val denies = when (spec["denies"].asText()) {
                "Nothing" -> false
                "Everything" -> true
                else -> hash(on, arguments, read)[0].toInt() and 1 == 0
            }
            return if (denies) Denied(on, spec["is_for_clients_only"]?.asBoolean() ?: false) else CheckerResult.Success
        }
    }
}

/** Long enough that what does not wait is done before. */
private suspend fun waitFor(spec: JsonNode?) {
    val timing = spec?.get("timing") ?: return
    val count = (timing["Yields"] ?: timing["Ticks"])?.asLong() ?: return
    delay(20 * count.coerceAtMost(10))
}

private class Denied(private val on: String, private val isForClientsOnly: Boolean) : CheckerResult.Error {
    override val error = IllegalStateException("access denied: $on")

    override fun isErrorForResolver(ctx: CheckerResultContext) = !isForClientsOnly

    override fun combine(fieldResult: CheckerResult.Error) =
        Denied("$on and its field", isForClientsOnly && !fieldResult.isErrorForResolver(CheckerResultContext()))
}

private fun schemaOf(sdl: String): EngineSchema {
    val registry = SchemaParser().parse(sdl)
    val never = DefaultSchemaFactory.IncludeNodeSchema.Never
    DefaultSchemaFactory.addDefaults(registry, includeNodeDefinition = never, includeNodeQueries = never, allowExisting = true)
    val wiring = RuntimeWiring.newRuntimeWiring().wiringFactory(ViaductWiringFactory(DefaultCoroutineInterop))
    DefaultSchemaFactory.defaultScalars().forEach { wiring.scalar(it) }
    return EngineSchema(SchemaGenerator().makeExecutableSchema(registry, wiring.build()))
}

/** All that was selected, or the first failure in it. */
private fun readAll(data: EngineObjectData.Sync): Map<String, Any?> = data.getSelections().associateWith { read(data.get(it)) }

private fun read(value: Any?): Any? = when (value) {
    is List<*> -> value.map(::read)
    is EngineObjectData.Sync -> readAll(value)
    else -> value
}

private fun hash(coordinate: String, arguments: Map<String, Any?>, read: Map<String, Any?>): ByteArray {
    val text = coordinate + canonical(arguments) + (if (read.isEmpty()) "" else canonical(read))
    return MessageDigest.getInstance("SHA-256").digest(text.toByteArray())
}

private fun canonical(value: Any?): String = when (value) {
    null -> "null"
    is Boolean -> value.toString()
    is Number -> BigDecimal(value.toString()).let { if (it.signum() == 0) "0" else it.stripTrailingZeros().toPlainString() }
    is Map<*, *> -> value.entries.sortedBy { it.key as String }.joinToString(",", "{", "}") { canonical(it.key) + ":" + canonical(it.value) }
    is List<*> -> value.joinToString(",", "[", "]") { canonical(it) }
    // `toString` leaves out seconds that are zero.
    is OffsetDateTime -> json.writeValueAsString(DateTimeFormatter.ISO_OFFSET_DATE_TIME.format(value))
    is OffsetTime -> json.writeValueAsString(DateTimeFormatter.ISO_OFFSET_TIME.format(value))
    else -> json.writeValueAsString(value.toString())
}

private fun list(node: JsonNode?): List<JsonNode> = node?.toList().orEmpty()

@Suppress("UNCHECKED_CAST")
private fun objectOf(node: JsonNode?): Map<String, Any?> = node?.let { json.treeToValue(it, Map::class.java) as Map<String, Any?> }.orEmpty()
