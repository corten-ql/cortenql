@file:Suppress("unused")
@file:OptIn(viaduct.apiannotations.InternalApi::class, viaduct.apiannotations.ExperimentalApi::class, viaduct.apiannotations.VisibleForTest::class)

package viaduct.tenant.parity

import viaduct.api.resolver.Resolver
import viaduct.api.types.OffsetCursor
import viaduct.tenant.parity.resolverbases.*

// Pages of a list, in each way to build one.

@Resolver("id")
class AuthorBooksConnection : AuthorResolvers.BooksConnection() {
    override suspend fun resolve(ctx: Context): BookConnection? {
        val n = number(ctx.getObjectValue().getIdOrThrow().internalID)
        val all = (1..n * 2).toList()
        return BookConnection.Builder(ctx).total(all.size).fromList(all, 3) { if (it == 4) null else ctx.bookRef(it) }.build()
    }
}

@Resolver
class QueryBooksPage : QueryResolvers.BooksPage() {
    override suspend fun resolve(ctx: Context): BookConnection = BookConnection.of(ctx) { fromList((1..BOOKS).toList(), 5) { ctx.bookRef(it) } }
}

@Resolver
class QueryBooksSlice : QueryResolvers.BooksSlice() {
    override suspend fun resolve(ctx: Context): BookConnection? {
        val (offset, limit) = ctx.arguments.toOffsetLimit()
        val items = (1..BOOKS).drop(offset).take(limit)
        return BookConnection.Builder(ctx).fromSlice(items, offset + limit < BOOKS) { ctx.bookRef(it) }.build()
    }
}

@Resolver
class QueryBooksEdges : QueryResolvers.BooksEdges() {
    override suspend fun resolve(ctx: Context): BookConnection? {
        val (offset, limit) = ctx.arguments.toOffsetLimit()
        val items = (1..BOOKS).filter { genre(it) == ctx.arguments.genre }.drop(offset).take(limit)
        val edges = items.mapIndexed { i, n -> BookEdge.Builder(ctx).cursor(OffsetCursor.fromOffset(offset + i).value).note("n$n").node(ctx.bookRef(n)).build() }
        return BookConnection.Builder(ctx).fromEdges(edges, hasNextPage = offset + limit < 4, hasPreviousPage = offset > 0).build()
    }
}
