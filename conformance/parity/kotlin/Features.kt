@file:Suppress("unused")
@file:OptIn(viaduct.apiannotations.InternalApi::class, viaduct.apiannotations.ExperimentalApi::class, viaduct.apiannotations.VisibleForTest::class)

package viaduct.tenant.parity

import viaduct.api.context.ExecutionContext
import viaduct.api.resolver.Resolver
import viaduct.tenant.parity.resolverbases.*

// Selective resolvers of fields.

internal fun part(ctx: ExecutionContext, n: Int): Part =
    Part.Builder(ctx).name("Part $n").size(n * 10).inner(if (n > 1) part(ctx, n - 1) else null).build()

@Resolver("name weight")
class FeatureHeading : FeatureResolvers.Heading() {
    override suspend fun resolve(ctx: Context): String? = "${ctx.getObjectValue().getNameOrThrow()}=${ctx.getObjectValue().getWeightOrThrow()}"
}

@Resolver("size inner { size }")
class PartBig : PartResolvers.Big() {
    override suspend fun resolve(ctx: Context): Boolean? = ctx.getObjectValue().getSizeOrThrow()!! + (ctx.getObjectValue().getInnerOrThrow()?.getSizeOrThrow() ?: 0) > 20
}

@Resolver
class QueryFeature : QueryResolvers.Feature() {
    override suspend fun resolve(ctx: Context): Feature? {
        val selections = ctx.selections()
        val n = ctx.arguments.n
        ctx.log("Query.feature $n ${selections.selectedFieldCoordinates().map { it.fieldName }.sorted()} ${ctx.ownedSelections().selectedFieldCoordinates().map { it.fieldName }.sorted()}")
        if (n == 0) return null
        check(n < 9) { "no feature $n" }
        val fields = Feature.Fields
        val feature = Feature.Builder(ctx)
        if (ctx.req.isComplete || selections.contains(fields.name)) feature.name("Feature $n")
        if (ctx.req.isComplete || selections.contains(fields.weight)) feature.weight(n)
        if (ctx.req.isComplete || selections.contains(fields.lead)) feature.lead(ctx.authorRef(n))
        if (ctx.req.isComplete || selections.contains(fields.part)) feature.part(part(ctx, n))
        if (ctx.req.isComplete || selections.contains(fields.parts)) feature.parts((1..n).map { part(ctx, it) })
        return feature.build()
    }
}

@Resolver
class QueryFeatures : QueryResolvers.Features() {
    override suspend fun resolve(ctx: Context): List<Feature>? {
        val selections = ctx.selections()
        ctx.log("Query.features ${ctx.arguments.n} ${selections.selectedFieldCoordinates().map { it.fieldName }.sorted()}")
        val fields = Feature.Fields
        return (1..ctx.arguments.n).map { n ->
            val feature = Feature.Builder(ctx)
            if (ctx.req.isComplete || selections.contains(fields.name)) feature.name("Feature $n")
            if (ctx.req.isComplete || selections.contains(fields.weight)) feature.weight(n)
            if (ctx.req.isComplete || selections.contains(fields.lead)) feature.lead(ctx.authorRef(n))
            if (ctx.req.isComplete || selections.contains(fields.part)) {
                val inner = selections.selectionSetFor(fields.part)
                val part = Part.Builder(ctx)
                if (ctx.req.isComplete || inner.contains(Part.Fields.name)) part.name("P$n")
                if (ctx.req.isComplete || inner.contains(Part.Fields.size)) part.size(n * 10)
                if (ctx.req.isComplete || inner.contains(Part.Fields.inner)) part.inner(if (n == 1) null else part(ctx, n - 1))
                feature.part(part.build())
            }
            if (ctx.req.isComplete || selections.contains(fields.parts)) feature.parts((1..n).map { part(ctx, it) })
            feature.build()
        }
    }
}

@Resolver
class QueryPlainFeature : QueryResolvers.PlainFeature() {
    override suspend fun resolve(ctx: Context): Feature? = Feature.Builder(ctx).name("Plain ${ctx.arguments.n}").weight(ctx.arguments.n)
        .lead(ctx.authorRef(ctx.arguments.n)).part(part(ctx, 2)).parts(listOf(part(ctx, 1), part(ctx, 3))).build()
}
