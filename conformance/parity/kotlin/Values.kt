@file:Suppress("unused")
@file:OptIn(viaduct.apiannotations.InternalApi::class, viaduct.apiannotations.ExperimentalApi::class, viaduct.apiannotations.VisibleForTest::class)

package viaduct.tenant.parity

import viaduct.api.resolver.Resolver
import viaduct.errors.ErroneousFieldException
import viaduct.errors.FieldError
import viaduct.tenant.parity.resolverbases.*

// Scalars, `@oneOf`, scopes and failures.

internal fun failure(kind: Int): String? = when (kind) {
    0 -> "fine"
    1 -> throw IllegalStateException("state $kind")
    2 -> throw IllegalArgumentException("argument $kind")
    3 -> throw ErroneousFieldException(listOf(FieldError("custom", extensions = mapOf("code" to "E3", "n" to 3)), FieldError("second")))
    4 -> throw IllegalStateException("")
    else -> null
}

@Resolver
class QueryViewer : QueryResolvers.Viewer() {
    override suspend fun resolve(ctx: Context): String? = ctx.req.viewer
}

@Resolver
class QueryInternalOnly : QueryResolvers.InternalOnly() {
    override suspend fun resolve(ctx: Context): String? = "internal"
}

@Resolver
class QueryPublicOnly : QueryResolvers.PublicOnly() {
    override suspend fun resolve(ctx: Context): String? = "public"
}

@Resolver
class QueryScalars : QueryResolvers.Scalars() {
    override suspend fun resolve(ctx: Context): Scalars? {
        val a = ctx.arguments
        return Scalars.Builder(ctx).intV(a.intV).floatV(a.floatV).string(a.string).booleanV(a.booleanV).id(a.id).longV(a.longV).shortV(a.shortV)
            .byteV(a.byteV).date(a.date).dateTime(a.dateTime).time(a.time).bigDecimal(a.bigDecimal).bigInteger(a.bigInteger).json(a.json)
            .genre(a.genre).ints(a.ints).nested(a.nested).build()
    }
}

@Resolver
class QueryFail : QueryResolvers.Fail() {
    override suspend fun resolve(ctx: Context): String? {
        ctx.log("Query.fail ${ctx.arguments.kind}")
        return failure(ctx.arguments.kind)
    }
}

@Resolver
class QueryFailInt : QueryResolvers.FailInt() {
    override suspend fun resolve(ctx: Context): Int = failure(ctx.arguments.kind)?.length ?: 7
}

@Resolver
class QueryFailList : QueryResolvers.FailList() {
    override suspend fun resolve(ctx: Context): List<Int>? = failure(ctx.arguments.kind)?.let { listOf(1, 2) }
}
