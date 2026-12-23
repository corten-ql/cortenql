@file:Suppress("unused")
@file:OptIn(viaduct.apiannotations.InternalApi::class, viaduct.apiannotations.ExperimentalApi::class, viaduct.apiannotations.VisibleForTest::class)

package viaduct.tenant.parity

import java.time.LocalDate
import viaduct.api.context.ExecutionContext
import viaduct.api.context.ResolverExecutionContext
import viaduct.api.resolver.Resolver
import viaduct.api.resolver.Variable
import viaduct.tenant.parity.resolverbases.*

// Nodes that are loaded one by one, fields that require others, and `@parent`.

internal const val AUTHORS = 6

internal fun genre(n: Int) = Genre.valueOf(listOf("FICTION", "NON_FICTION", "SCIENCE")[Math.floorMod(n, 3)])

internal fun nameOf(ctx: ExecutionContext, n: Int): String? = ctx.req.names["a$n"] ?: if (n == 4) null else "Author $n"

internal fun ResolverExecutionContext<*>.authorRef(n: Int) = ref(globalIDFor(Author.Reflection, "a$n"))

internal fun author(ctx: ResolverExecutionContext<*>, id: String): Author {
    val n = number(id)
    require(n in 1..AUTHORS) { "no author $id" }
    return Author.Builder(ctx)
        .id(ctx.globalIDFor(Author.Reflection, id))
        .name(nameOf(ctx, n))
        .email("$id@x.org")
        .born(LocalDate.of(1950 + n, n, 10 + n))
        .genres((0 until n % 3).map { genre(n + it) })
        .rivalId(if (n == AUTHORS) null else ctx.globalIDFor(Author.Reflection, "a${n + 1}"))
        .rival(if (n == AUTHORS) null else ctx.authorRef(n + 1))
        .favorite(if (n == 5) ctx.bookRef(99) else if (n % 2 == 1) ctx.bookRef(n) else ctx.magazineRef(n - 1))
        .liked(listOf(ctx.bookRef(n), null, ctx.magazineRef(n), tip(ctx, n), ctx.pamphletRef(n), ctx.authorRef(n)))
        .secret("secret $n")
        .build()
}

@Resolver
class AuthorNode : NodeResolvers.Author() {
    override suspend fun resolve(ctx: Context): Author {
        ctx.log("Author ${ctx.id.internalID}")
        return author(ctx, ctx.id.internalID)
    }
}

@Resolver("name")
class AuthorTag : AuthorResolvers.Tag() {
    override suspend fun resolve(ctx: Context): String? {
        ctx.log("Author.tag ${ctx.arguments.prefix}")
        return ctx.getObjectValue().getNameOrThrow()?.let { "${ctx.arguments.prefix}$it" }
    }
}

@Resolver("fragment _ on Author { name }")
class AuthorDisplayName : AuthorResolvers.DisplayName() {
    override suspend fun resolve(ctx: Context): String {
        ctx.log("Author.displayName ${ctx.arguments.upper} ${ctx.arguments.title}")
        val name = ctx.getObjectValue().getNameOrThrow() ?: "anonymous"
        val text = ctx.arguments.title?.let { "$it $name" } ?: name
        return if (ctx.arguments.upper == true) text.uppercase() else text
    }
}

@Resolver(
    "fragment _ on Author { name born @include(if: \$long) genres @skip(if: \$long) }",
    variables = [Variable("long", fromArgument = "long")]
)
class AuthorLabel : AuthorResolvers.Label() {
    override suspend fun resolve(ctx: Context): String? {
        val author = ctx.getObjectValue()
        return if (ctx.arguments.long) "${author.getName()} ${author.getBornOrThrow()}" else "${author.getName()} ${author.getGenresOrThrow().joinToString("+") { it.name }}"
    }
}

@Resolver("secret")
class AuthorSecretLength : AuthorResolvers.SecretLength() {
    override suspend fun resolve(ctx: Context): Int? = ctx.getObjectValue().getSecretOrThrow()?.length
}

@Resolver("email name")
class AuthorContact : AuthorResolvers.Contact() {
    override suspend fun resolve(ctx: Context): String? {
        ctx.log("Author.contact")
        return "${ctx.getObjectValue().getNameOrThrow()} <${ctx.getObjectValue().getEmailOrThrow()}>"
    }
}

@Resolver("email name")
class AuthorContactSoft : AuthorResolvers.ContactSoft() {
    override suspend fun resolve(ctx: Context): String? = "${ctx.getObjectValue().getName()} <${ctx.getObjectValue().getEmail()}>"
}

@Resolver("rivalId rival { name }")
class AuthorRivalName : AuthorResolvers.RivalName() {
    override suspend fun resolve(ctx: Context): String? = "${show(ctx.getObjectValue().getRivalIdOrThrow())} ${ctx.getObjectValue().getRivalOrThrow()?.getNameOrThrow()}"
}

@Resolver("first: tag(prefix: \"1\") second: tag(prefix: \"2\") n: name")
class AuthorAliased : AuthorResolvers.Aliased() {
    override suspend fun resolve(ctx: Context): String? {
        val author = ctx.getObjectValue()
        return "${author.getTagOrThrow("first")} ${author.getTagOrThrow("second")} ${author.getName("n")}"
    }
}

@Resolver("id")
class AuthorProfile : AuthorResolvers.Profile() {
    override suspend fun resolve(ctx: Context): Profile? {
        val n = number(ctx.getObjectValue().getIdOrThrow().internalID)
        return if (n == 3) null else Profile.Builder(ctx).bio("Bio $n").build()
    }
}

@Resolver("owner { name displayName(title: \"Dr\") }")
class ProfileOwnerName : ProfileResolvers.OwnerName() {
    override suspend fun resolve(ctx: Context): String? = ctx.getObjectValue().getOwnerOrThrow()?.let { "${it.getNameOrThrow()} / ${it.getDisplayNameOrThrow()}" }
}

@Resolver
class ProfileBadges : ProfileResolvers.Badges() {
    override suspend fun resolve(ctx: Context): List<Badge>? = (1..ctx.arguments.n).map { Badge.Builder(ctx).level(it).build() }
}

@Resolver("level holder { bio owner { name } }")
class BadgeLine : BadgeResolvers.Line() {
    override suspend fun resolve(ctx: Context): String? {
        val badge = ctx.getObjectValue()
        val holder = badge.getHolderOrThrow()!!
        return "${badge.getLevelOrThrow()} ${holder.getBioOrThrow()} ${holder.getOwnerOrThrow()?.getNameOrThrow()}"
    }
}

@Resolver
class QueryAuthor : QueryResolvers.Author() {
    override suspend fun resolve(ctx: Context): Author? {
        ctx.log("Query.author ${show(ctx.arguments.id)}")
        return if (ctx.arguments.id.internalID == "none") null else ctx.ref(ctx.arguments.id)
    }
}

@Resolver
class QueryAuthors : QueryResolvers.Authors() {
    override suspend fun resolve(ctx: Context): List<Author> {
        ctx.log("Query.authors ${show(ctx.arguments.ids)} ${ctx.arguments.limit}")
        val ids = ctx.arguments.ids ?: (1..AUTHORS).map { ctx.globalIDFor(Author.Reflection, "a$it") }
        return ids.take(ctx.arguments.limit ?: 99).map { ctx.ref(it) }
    }
}

@Resolver
class QueryAuthorBuilt : QueryResolvers.AuthorBuilt() {
    override suspend fun resolve(ctx: Context): Author? = author(ctx, "a${ctx.arguments.n}")
}

@Resolver
class QueryNamed : QueryResolvers.Named() {
    override suspend fun resolve(ctx: Context): Named? = if (ctx.arguments.n % 2 == 0) ctx.authorRef(ctx.arguments.n) else author(ctx, "a${ctx.arguments.n}")
}
