@file:Suppress("unused")
@file:OptIn(viaduct.apiannotations.InternalApi::class, viaduct.apiannotations.ExperimentalApi::class, viaduct.apiannotations.VisibleForTest::class)

package viaduct.tenant.parity

import viaduct.api.context.VariablesProviderContext
import viaduct.api.documents.GraphQLOperation
import viaduct.api.documents.QueryFromAnnotation
import viaduct.api.resolver.Resolver
import viaduct.api.resolver.Variable
import viaduct.api.resolver.Variables
import viaduct.api.resolver.VariablesProvider
import viaduct.tenant.parity.resolverbases.*

// What resolvers read from the query type: requirements with variables, named fragments and `ctx.query`.

@Resolver(
    queryValueFragment = "fragment _ on Query { author(id: \$id) { name books(limit: \$n) { title } } }",
    variables = [Variable("id", fromArgument = "id"), Variable("n", fromArgument = "n")]
)
class QueryCombined : QueryResolvers.Combined() {
    override suspend fun resolve(ctx: Context): String? = ctx.getQueryValue().getAuthorOrThrow()?.let { "${it.getNameOrThrow()} ${it.getBooksOrThrow()?.map { book -> book?.getTitleOrThrow() }}" }
}

@Resolver(
    queryValueFragment = "fragment _ on Query { one: author(id: \$id) { name } two: author(id: \$id) { tag(prefix: \$rid) } }",
    variables = [Variable("id", fromArgument = "id"), Variable("rid", fromQueryField = "one.name")]
)
class QueryChained : QueryResolvers.Chained() {
    override suspend fun resolve(ctx: Context): String? = ctx.getQueryValue().getAuthorOrThrow("two")?.getTagOrThrow()
}

@Resolver(queryValueFragment = "author(id: \$id) { displayName(upper: \$up) }")
class QueryViaProvider : QueryResolvers.ViaProvider() {
    override suspend fun resolve(ctx: Context): String? = ctx.getQueryValue().getAuthorOrThrow()?.getDisplayNameOrThrow()

    @Variables("id: ID!", "up: Boolean")
    class Provider : VariablesProvider<Query_ViaProvider_Arguments> {
        override suspend fun provide(context: VariablesProviderContext<Query_ViaProvider_Arguments>): Map<String, Any?> {
            val id = context.globalIDFor(Author.Reflection, "a2")
            return when (context.arguments.kind) {
                "up" -> mapOf("id" to id, "up" to true)
                "null" -> mapOf("id" to id, "up" to null)
                "omit" -> mapOf("id" to id)
                "extra" -> mapOf("id" to id, "up" to true, "more" to 1)
                "bad" -> throw IllegalStateException("bad provider")
                else -> mapOf("id" to id, "up" to false)
            }
        }
    }
}

@Resolver(
    queryValueFragment = "fragment Main on Query { author(id: \$id) { ...AuthorCard } }",
    variables = [Variable("id", fromArgument = "id")]
)
class QueryViaFragment : QueryResolvers.ViaFragment() {
    override suspend fun resolve(ctx: Context): String? = ctx.getQueryValue().getAuthorOrThrow()?.let {
        "${show(it.getIdOrThrow())} ${it.getNameOrThrow()} ${it.getBornOrThrow()} ${it.getDisplayNameOrThrow()}"
    }
}

@GraphQLOperation("query(\$id: ID!, \$short: Boolean!) { author(id: \$id) { ...AuthorCard books(limit: 1) @skip(if: \$short) { title summary(length: null) } } }")
object SubOperation : QueryFromAnnotation()

@Resolver
class QueryViaSub : QueryResolvers.ViaSub() {
    override suspend fun resolve(ctx: Context): String? {
        val short = ctx.arguments.short ?: true
        val author = ctx.query(SubOperation, mapOf("id" to ctx.arguments.id, "short" to short)).getAuthorOrThrow() ?: return "nobody"
        return "${author.getDisplayNameOrThrow()} ${if (short) "-" else author.getBooksOrThrow()?.map { it?.getSummaryOrThrow() }}"
    }
}

@GraphQLOperation("query(\$id: ID!) { node(id: \$id) { __typename id ... on Titled { title } ... on Named { name } } }")
object NodeOperation : QueryFromAnnotation()

@Resolver
class QueryViaNode : QueryResolvers.ViaNode() {
    override suspend fun resolve(ctx: Context): String? = when (val node = ctx.query(NodeOperation, mapOf("id" to ctx.arguments.id)).getNodeOrThrow()) {
        is Author -> "author ${node.getNameOrThrow()}"
        is Book -> "book ${node.getTitleOrThrow()}"
        is Magazine -> "magazine ${node.getTitleOrThrow()}"
        is Pamphlet -> "pamphlet ${node.getTitleOrThrow()}"
        null -> "nothing"
        else -> "other"
    }
}
