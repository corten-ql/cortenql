@file:Suppress("unused")
@file:OptIn(viaduct.apiannotations.InternalApi::class, viaduct.apiannotations.ExperimentalApi::class, viaduct.apiannotations.VisibleForTest::class)

package viaduct.tenant.parity

import viaduct.api.resolver.Resolver
import viaduct.tenant.parity.resolverbases.*

// Namespaces, and references to root fields.

@Resolver
class LibraryStatsResolver : LibraryResolvers.Stats() {
    override suspend fun resolve(ctx: Context): LibraryStats? {
        ctx.log("Library.stats")
        val counts = Genre.values().map { genre -> GenreCount.Builder(ctx).genre(genre).count((1..BOOKS).count { genre(it) == genre }).build() }
        return LibraryStats.Builder(ctx).books(BOOKS).authors(AUTHORS).ratio(BOOKS.toDouble() / 7).perGenre(counts).build()
    }
}

@Resolver
class LibraryMakeCover : LibraryResolvers.MakeCover() {
    override suspend fun resolve(ctx: Context): Cover? {
        val a = ctx.arguments
        ctx.log("Library.makeCover ${a.color} ${a.range?.let { "${it.from}..${it.to}" }} ${a.size}")
        check(a.color != "bad") { "bad color" }
        return Cover.Builder(ctx).color(a.color).size(a.size).artist(a.range?.let { ctx.authorRef(it.from) }).build()
    }
}

@Resolver
class DeepAnswer : DeepLibraryResolvers.Answer() {
    override suspend fun resolve(ctx: Context): Int? = 42 + (ctx.arguments.plus ?: -42)
}

@Resolver
class DeepFeature : DeepLibraryResolvers.Feature() {
    override suspend fun resolve(ctx: Context): Feature? = ctx.ref(Query.plainFeature { n(ctx.arguments.n) })
}

@Resolver
class QueryRefCover : QueryResolvers.RefCover() {
    override suspend fun resolve(ctx: Context): Cover? {
        val a = ctx.arguments
        return ctx.ref(
            Library.makeCover {
                color(a.color)
                range(Range.Builder(ctx).from(2).build())
                if (a.size != null) size(a.size)
            }
        )
    }
}

@Resolver
class QueryRefStats : QueryResolvers.RefStats() {
    override suspend fun resolve(ctx: Context): LibraryStats? = ctx.ref(Library.stats())
}

@Resolver
class QuerySpin : QueryResolvers.Spin() {
    override suspend fun resolve(ctx: Context): Tip? {
        val depth = ctx.arguments.depth
        ctx.log("Query.spin $depth")
        return Tip.Builder(ctx).text("spin $depth").about(if (depth > 0) ctx.ref(Query.spin { depth(depth - 1) }) else null).build()
    }
}
