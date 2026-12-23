@file:Suppress("unused")
@file:OptIn(viaduct.apiannotations.InternalApi::class, viaduct.apiannotations.ExperimentalApi::class, viaduct.apiannotations.VisibleForTest::class)

package viaduct.tenant.parity

import viaduct.api.documents.GraphQLOperation
import viaduct.api.documents.MutationFromAnnotation
import viaduct.api.documents.QueryFromAnnotation
import viaduct.api.resolver.Resolver
import viaduct.tenant.parity.resolverbases.*

// Mutations and what they change within a request.

@Resolver
class MutationBump : MutationResolvers.Bump() {
    override suspend fun resolve(ctx: Context): Int {
        ctx.log("Mutation.bump ${ctx.arguments.by}")
        check(ctx.arguments.by != 13) { "unlucky" }
        return ctx.req.counter.addAndGet(ctx.arguments.by)
    }
}

@Resolver
class MutationCounter : MutationResolvers.Counter() {
    override suspend fun resolve(ctx: Context): Int? = ctx.req.counter.get()
}

@Resolver
class MutationAddBook : MutationResolvers.AddBook() {
    override suspend fun resolve(ctx: Context): Book? {
        val input = ctx.arguments.input
        return Book.Builder(ctx).id(ctx.globalIDFor(Book.Reflection, "b77")).title(input.title).genre(input.genre).price(input.price)
            .published(input.published).metadata(input.metadata).author(ctx.ref(input.authorId)).build()
    }
}

@Resolver
class MutationRename : MutationResolvers.Rename() {
    override suspend fun resolve(ctx: Context): Author? {
        ctx.log("Mutation.rename ${show(ctx.arguments.id)} ${ctx.arguments.name}")
        ctx.arguments.name?.let { ctx.req.names[ctx.arguments.id.internalID] = it }
        return ctx.ref(ctx.arguments.id)
    }
}

@GraphQLOperation("mutation(\$n: Int!, \$id: ID!) { a: bump(by: \$n) b: bump(by: 2) rename(id: \$id, name: \"Piped\") { name displayName(upper: true) } }")
object PipeOperation : MutationFromAnnotation()

@GraphQLOperation("{ authors(limit: 2) { name } }")
object NamesOperation : QueryFromAnnotation()

@Resolver
class MutationPipeline : MutationResolvers.Pipeline() {
    override suspend fun resolve(ctx: Context): String? {
        val id = ctx.globalIDFor(Author.Reflection, "a2")
        val result = ctx.mutation(PipeOperation, mapOf("n" to ctx.arguments.n, "id" to id))
        val names = ctx.query(NamesOperation).getAuthorsOrThrow().map { it.getNameOrThrow() }
        return "${result.getBumpOrThrow("a")} ${result.getBumpOrThrow("b")} ${result.getRenameOrThrow()?.getDisplayNameOrThrow()} $names"
    }
}

@Resolver
class MutationFailing : MutationResolvers.Failing() {
    override suspend fun resolve(ctx: Context): String? = failure(ctx.arguments.kind)
}

@Resolver
class LibraryReset : LibraryMutationsResolvers.Reset() {
    override suspend fun resolve(ctx: Context): Int {
        ctx.req.counter.set(0)
        return 0
    }
}

@GraphQLOperation("{ viewer }")
object ViewerOperation : QueryFromAnnotation()

@Resolver
class LibraryBumpTwice : LibraryMutationsResolvers.BumpTwice() {
    override suspend fun resolve(ctx: Context): Int? {
        ctx.query(ViewerOperation).getViewerOrThrow()
        return ctx.req.counter.addAndGet(ctx.arguments.by * 2)
    }
}

@Resolver
class MutationPurge : MutationResolvers.Purge() {
    override suspend fun resolve(ctx: Context): Boolean? = true
}
