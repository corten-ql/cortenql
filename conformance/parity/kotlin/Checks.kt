@file:Suppress("unused")
@file:OptIn(viaduct.apiannotations.InternalApi::class, viaduct.apiannotations.ExperimentalApi::class, viaduct.apiannotations.VisibleForTest::class)

package viaduct.tenant.parity

import viaduct.api.resolver.Resolver
import viaduct.engine.api.CheckerResult
import viaduct.engine.api.CheckerResultContext
import viaduct.engine.api.EngineExecutionContext
import viaduct.engine.api.EngineObjectData
import viaduct.engine.api.EngineSchema
import viaduct.engine.api.FromArgumentVariable
import viaduct.engine.api.RequiredSelectionSet
import viaduct.engine.api.VariablesResolver
import viaduct.engine.api.select.SelectionsParser
import viaduct.engine.api.spi.CheckerExecutor
import viaduct.engine.api.spi.CheckerExecutorFactory
import viaduct.tenant.parity.resolverbases.*

// Access checkers of fields and types.

@Resolver
class QueryGuarded : QueryResolvers.Guarded() {
    override suspend fun resolve(ctx: Context): String? {
        ctx.log("Query.guarded ${ctx.arguments.level}")
        return "level ${ctx.arguments.level}"
    }
}

private class Denied(override val error: Exception, private val forResolver: Boolean) : CheckerResult.Error {
    override fun isErrorForResolver(ctx: CheckerResultContext) = forResolver

    override fun combine(fieldResult: CheckerResult.Error): CheckerResult.Error = fieldResult
}

private class Check(
    private val name: String,
    type: String,
    fragment: String?,
    private val forResolver: Boolean = true,
    fromArguments: Map<String, String> = emptyMap(),
    private val denies: suspend (Request, Map<String, Any?>, EngineObjectData.Sync?) -> Boolean,
) : CheckerExecutor {
    override val requiredSelectionSets: Map<String, RequiredSelectionSet?> = if (fragment == null) emptyMap() else {
        val selections = SelectionsParser.parse(type, fragment)
        val variables = fromArguments.map { (name, path) -> FromArgumentVariable(name, path) }
        mapOf("it" to RequiredSelectionSet(selections, VariablesResolver.fromSelectionSetVariables(selections, null, variables, true), true))
    }

    override suspend fun execute(
        arguments: Map<String, Any?>,
        objectDataMap: Map<String, EngineObjectData.Sync>,
        context: EngineExecutionContext,
        checkerType: CheckerExecutor.CheckerType,
    ): CheckerResult {
        val denied = denies(context.requestContext as Request, arguments, objectDataMap["it"])
        return if (denied) Denied(IllegalStateException("denied $name"), forResolver) else CheckerResult.Success
    }
}

internal object Checks : CheckerExecutorFactory {
    private val id = { text: Any? -> viaduct.service.api.spi.globalid.GlobalIDCodecDefault.deserialize(text as String).localID }

    override fun checkerExecutorForField(schema: EngineSchema, typeName: String, fieldName: String): CheckerExecutor? = when ("$typeName.$fieldName") {
        "Author.email" -> Check("email", typeName, "id") { req, _, author -> req.viewer != "admin" && req.viewer != id(author!!.get("id")) }
        "Author.rivalId" -> Check("rivalId", typeName, null, forResolver = false) { req, _, _ -> req.viewer == null }
        "Query.guarded" -> Check("guarded", typeName, null) { req, arguments, _ -> req.viewer != "admin" && (arguments["level"] as Int) > 2 }
        "Mutation.rename" -> Check("rename", typeName, null) { req, _, _ -> req.viewer == null }
        "Book.sales" -> Check("sales", typeName, "title author { name }") { _, _, book -> (book!!.get("author") as EngineObjectData.Sync?)?.get("name") == null }
        "Book.summary" -> Check("summary", typeName, null) { req, _, _ -> if (req.viewer == "crash") throw IllegalArgumentException("check crashed") else false }
        "Author.label" -> Check("label", typeName, "displayName(upper: \$up)", fromArguments = mapOf("up" to "long")) { _, _, author -> author!!.get("displayName") == "AUTHOR 2" }
        else -> null
    }

    override fun checkerExecutorForType(schema: EngineSchema, typeName: String): CheckerExecutor? = when (typeName) {
        "Magazine" -> Check("Magazine", typeName, "issue") { _, _, magazine -> magazine!!.get("issue") == 3 }
        "Review" -> Check("Review", typeName, "rating") { _, _, review -> review!!.get("rating") == 1 }
        "Tip" -> Check("Tip", typeName, null) { req, _, _ -> req.viewer == "blocked" }
        "Author" -> Check("Author", typeName, "id") { req, _, author -> req.viewer == "blocked" && id(author!!.get("id")) == "a2" }
        else -> null
    }
}
