@file:Suppress("unused")
@file:OptIn(viaduct.apiannotations.InternalApi::class, viaduct.apiannotations.ExperimentalApi::class, viaduct.apiannotations.VisibleForTest::class)

package viaduct.tenant.parity

import viaduct.api.FieldValue
import viaduct.api.batch.batchByOwnFields
import viaduct.api.context.ResolverExecutionContext
import viaduct.api.resolver.Resolver
import viaduct.tenant.parity.resolverbases.*

// Selective resolvers, which give only what is selected, and interfaces and unions.

internal fun ResolverExecutionContext<*>.magazineRef(n: Int) = ref(globalIDFor(Magazine.Reflection, "m$n"))

internal fun ResolverExecutionContext<*>.pamphletRef(n: Int) = ref(globalIDFor(Pamphlet.Reflection, "p$n"))

@Resolver
class MagazineNode : NodeResolvers.Magazine() {
    override suspend fun resolve(ctx: Context): Magazine {
        val id = ctx.id.internalID
        val n = number(id)
        val selections = ctx.selections()
        ctx.log("Magazine $id ${selections.selectedFieldCoordinates().map { it.fieldName }.sorted()} ${ctx.ownedSelections().selectedFieldCoordinates().map { it.fieldName }.sorted()}")
        require(n in 1..4) { "no magazine $id" }
        val magazine = Magazine.Builder(ctx)
        val fields = Magazine.Fields
        if (ctx.req.isComplete || selections.contains(fields.id)) magazine.id(ctx.id)
        if (ctx.req.isComplete || selections.contains(fields.title)) magazine.title("Magazine $n")
        if (ctx.req.isComplete || selections.contains(fields.issue)) magazine.issue(n)
        if (ctx.req.isComplete || selections.contains(fields.editor)) magazine.editor(ctx.authorRef(n))
        if (ctx.req.isComplete || selections.contains(fields.cover)) {
            val inner = selections.selectionSetFor(fields.cover)
            val cover = Cover.Builder(ctx)
            if (ctx.req.isComplete || inner.contains(Cover.Fields.color)) cover.color(if (n == 2) null else "red$n")
            if (ctx.req.isComplete || inner.contains(Cover.Fields.size)) cover.size(n)
            if (ctx.req.isComplete || inner.contains(Cover.Fields.artist)) cover.artist(ctx.authorRef(n + 1))
            magazine.cover(cover.build())
        }
        if (ctx.req.isComplete || selections.contains(fields.articles)) {
            val inner = selections.selectionSetFor(fields.articles)
            magazine.articles(
                (1..n).map {
                    val article = Article.Builder(ctx)
                    if (ctx.req.isComplete || inner.contains(Article.Fields.title)) article.title("Article $n.$it")
                    if (ctx.req.isComplete || inner.contains(Article.Fields.words)) article.words(it * 50)
                    if (ctx.req.isComplete || inner.contains(Article.Fields.writer)) article.writer(if (it == 2) null else ctx.authorRef(it))
                    article.build()
                }
            )
        }
        return magazine.build()
    }
}

@Resolver("title issue")
class MagazineHeadline : MagazineResolvers.Headline() {
    override suspend fun resolve(ctx: Context): String? = "${ctx.getObjectValue().getTitleOrThrow()} #${ctx.getObjectValue().getIssueOrThrow()}"
}

@Resolver("issue")
class MagazineSponsor : MagazineResolvers.Sponsor() {
    override suspend fun resolve(ctx: Context): Author? = ctx.authorRef(ctx.getObjectValue().getIssueOrThrow()!! + 2)
}

@Resolver("cover { size artist { name } caption(lang: \"de\") }")
class MagazineCoverLine : MagazineResolvers.CoverLine() {
    override suspend fun resolve(ctx: Context): String? = ctx.getObjectValue().getCoverOrThrow()?.let { "${it.getSizeOrThrow()} ${it.getArtistOrThrow()?.getNameOrThrow()} ${it.getCaptionOrThrow()}" }
}

@Resolver("color")
class CoverCaption : CoverResolvers.Caption() {
    override suspend fun resolve(ctx: Context): String? = "${ctx.arguments.lang}:${ctx.getObjectValue().getColorOrThrow()}"
}

@Resolver("title words")
class ArticleTeaser : ArticleResolvers.Teaser() {
    override suspend fun resolve(ctx: Context): String? = "${ctx.getObjectValue().getTitleOrThrow()} (${ctx.getObjectValue().getWordsOrThrow()})"
}

@Resolver
class PamphletNode : NodeResolvers.Pamphlet() {
    override suspend fun batchResolve(contexts: List<Context>): Map<Context, FieldValue<Pamphlet>> =
        batchByOwnFields(contexts) { group ->
            group.contexts.first().log("Pamphlet group ${group.contexts.map { it.id.internalID }.sorted()} ${group.key.map { it.fieldName }.sorted()}")
            check(group.contexts.none { it.id.internalID == "p6" }) { "group with p6" }
            group.contexts.associateWith { ctx ->
                val n = number(ctx.id.internalID)
                if (n !in 1..5 || n == 4) return@associateWith FieldValue.ofError(IllegalArgumentException("no pamphlet p$n"))
                val fields = Pamphlet.Fields
                val selections = ctx.selections()
                val pamphlet = Pamphlet.Builder(ctx)
                if (ctx.req.isComplete || selections.contains(fields.id)) pamphlet.id(ctx.id)
                if (ctx.req.isComplete || selections.contains(fields.title)) pamphlet.title("Pamphlet $n")
                if (ctx.req.isComplete || selections.contains(fields.topic)) pamphlet.topic("Topic $n")
                if (ctx.req.isComplete || selections.contains(fields.folds)) pamphlet.folds(n)
                if (ctx.req.isComplete || selections.contains(fields.about)) pamphlet.about(if (n == 1) ctx.bookRef(1) else if (n == 2) ctx.magazineRef(2) else tip(ctx, n))
                FieldValue.ofValue(pamphlet.build())
            }
        }
}

@Resolver("folds topic")
class PamphletSlogan : PamphletResolvers.Slogan() {
    override suspend fun resolve(ctx: Context): String? = "${ctx.getObjectValue().getTopicOrThrow()}x${ctx.getObjectValue().getFoldsOrThrow()}"
}

@Resolver("favorite { __typename id title ... on Book { price } ... on Magazine { issue } }")
class AuthorFavoriteTitle : AuthorResolvers.FavoriteTitle() {
    override suspend fun resolve(ctx: Context): String? = when (val favorite = ctx.getObjectValue().getFavoriteOrThrow()) {
        is Book -> "book ${favorite.getTitleOrThrow()} ${(favorite.getPriceOrThrow() ?: 0.0) >= 2.0}"
        is Magazine -> "magazine ${favorite.getTitleOrThrow()} ${favorite.getIssueOrThrow()}"
        null -> "nothing"
        else -> "other"
    }
}

@Resolver
class QueryMagazine : QueryResolvers.Magazine() {
    override suspend fun resolve(ctx: Context): Magazine? = ctx.magazineRef(ctx.arguments.n)
}

@Resolver
class QueryPamphlets : QueryResolvers.Pamphlets() {
    override suspend fun resolve(ctx: Context): List<Pamphlet?>? = ctx.arguments.ns.map { if (it == 0) null else ctx.pamphletRef(it) }
}

@Resolver
class QuerySearch : QueryResolvers.Search() {
    override suspend fun resolve(ctx: Context): List<SearchResult?>? = ctx.arguments.text.map { c ->
        val n = c.digitToIntOrNull()
        when (c) {
            'a' -> ctx.authorRef(1)
            'b' -> ctx.bookRef(2)
            'm' -> ctx.magazineRef(1)
            'x' -> ctx.magazineRef(3)
            'p' -> ctx.pamphletRef(2)
            't' -> tip(ctx, 1)
            'A' -> author(ctx, "a2")
            else -> n?.let { ctx.authorRef(it) }
        }
    }
}

@Resolver
class QueryTitled : QueryResolvers.Titled() {
    override suspend fun resolve(ctx: Context): List<Titled?>? = ctx.arguments.ids.map { id ->
        when (id.type.name) {
            "Book" -> ctx.bookRef(number(id.internalID))
            "Magazine" -> ctx.magazineRef(number(id.internalID))
            "Pamphlet" -> ctx.pamphletRef(number(id.internalID))
            else -> throw IllegalArgumentException("not titled: ${id.type.name}")
        }
    }
}
