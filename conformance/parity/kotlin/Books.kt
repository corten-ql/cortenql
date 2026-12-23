@file:Suppress("unused")
@file:OptIn(viaduct.apiannotations.InternalApi::class, viaduct.apiannotations.ExperimentalApi::class, viaduct.apiannotations.VisibleForTest::class)

package viaduct.tenant.parity

import java.math.BigDecimal
import java.math.BigInteger
import java.time.Instant
import viaduct.api.FieldValue
import viaduct.api.context.ResolverExecutionContext
import viaduct.api.resolver.Resolver
import viaduct.api.resolver.Variable
import viaduct.tenant.parity.resolverbases.*

// Nodes and fields that are loaded in batches, input objects with defaults, unions and backing data.

internal const val BOOKS = 12

class StatsData(val books: Int, val word: String)

internal fun ResolverExecutionContext<*>.bookRef(n: Int) = ref(globalIDFor(Book.Reflection, "b$n"))

internal fun book(ctx: ResolverExecutionContext<*>, id: String): Book {
    val n = number(id)
    require(n in 1..BOOKS) { "no book $id" }
    return Book.Builder(ctx)
        .id(ctx.globalIDFor(Book.Reflection, id))
        .title("Book $n")
        .genre(genre(n))
        .price(if (n % 4 == 0) null else n * 1.25)
        .pages(if (n == 11) 9007199254740993 else n * 100L)
        .published(if (n == 3) Instant.parse("2003-03-03T03:03:03.120Z") else if (n == 6) null else Instant.parse("2001-01-01T00:00:00Z").plusSeconds(n * 86461L))
        .author(ctx.authorRef(if (n == 7) 9 else (n - 1) % AUTHORS + 1))
        .metadata(if (n % 5 == 0) null else mapOf("n" to n, "tags" to listOf("x", null, true), "deep" to mapOf("f" to 1.5, "e" to emptyMap<String, Any?>())))
        .score(BigDecimal("$n.50"))
        .sales(BigInteger("100000000000000000000") + BigInteger.valueOf(n.toLong()))
        .matrix(listOf(listOf(n, null), null, emptyList()))
        .tags((1..n % 3).map { "t$it" })
        .related(if (n > 10) null else listOf(ctx.bookRef(n + 1), ctx.magazineRef(1 + n % 4)))
        .cost(n * 0.5)
        .build()
}

internal fun review(ctx: ResolverExecutionContext<*>, rating: Int): Review = Review.Builder(ctx)
    .code("r$rating")
    .rating(rating)
    .text(if (rating % 2 == 0) null else "Text $rating")
    .reviewer(if (rating == 0) null else ctx.authorRef(rating))
    .reply(if (rating == 3) review(ctx, 2) else if (rating == 4) review(ctx, 1) else null)
    .build()

internal fun tip(ctx: ResolverExecutionContext<*>, n: Int) = Tip.Builder(ctx).text("Tip $n").about(if (n % 2 == 0) null else ctx.authorRef(n)).build()

@Resolver
class BookNode : NodeResolvers.Book() {
    override suspend fun batchResolve(contexts: List<Context>): Map<Context, FieldValue<Book>> {
        return contexts.associateWith { ctx ->
            ctx.log("Book ${ctx.id.internalID}")
            try {
                FieldValue.ofValue(book(ctx, ctx.id.internalID))
            } catch (e: IllegalArgumentException) {
                FieldValue.ofError(e)
            }
        }
    }
}

@Resolver("fragment _ on Book { title author { ...AuthorName displayName(upper: true) } }")
class BookSummary : BookResolvers.Summary() {
    override suspend fun resolve(ctx: Context): String? {
        ctx.log("Book.summary ${ctx.arguments.length}")
        val book = ctx.getObjectValue()
        val text = "${book.getTitleOrThrow()} by ${book.getAuthorOrThrow()?.getDisplayNameOrThrow()}"
        return ctx.arguments.length?.let { text.take(it) } ?: text
    }
}

@Resolver(objectValueFragment = "id", queryValueFragment = "guarded(level: 1)")
class BookStock : BookResolvers.Stock() {
    override suspend fun batchResolve(contexts: List<Context>): List<FieldValue<Int?>> {
        return contexts.map { ctx ->
            val n = number(ctx.getObjectValue().getIdOrThrow().internalID)
            when {
                n == 2 -> FieldValue.ofError(IllegalStateException("no stock for b2"))
                n % 4 == 0 -> FieldValue.ofValue(null)
                else -> FieldValue.ofValue(n + ctx.getQueryValue().getGuardedOrThrow()!!.length)
            }
        }
    }
}

@Resolver("id")
class BookReviews : BookResolvers.Reviews() {
    override suspend fun resolve(ctx: Context): List<Review> {
        val n = number(ctx.getObjectValue().getIdOrThrow().internalID)
        ctx.log("Book.reviews b$n ${ctx.arguments.min}")
        return (1..n % 5).filter { it >= (ctx.arguments.min ?: 0) }.map { review(ctx, it) }
    }
}

@Resolver("id")
class BookIsbn : BookResolvers.Isbn() {
    override suspend fun resolve(ctx: Context): String {
        val n = number(ctx.getObjectValue().getIdOrThrow().internalID)
        check(n % 5 != 0) { "no isbn for b$n" }
        return "isbn-$n"
    }
}

@Resolver("id")
class BookSequel : BookResolvers.Sequel() {
    override suspend fun resolve(ctx: Context): Book? {
        val n = number(ctx.getObjectValue().getIdOrThrow().internalID)
        return if (n % 2 == 0) null else ctx.bookRef(n + 1)
    }
}

@Resolver("id")
class BookCoAuthor : BookResolvers.CoAuthor() {
    override suspend fun resolve(ctx: Context): Author = ctx.authorRef(number(ctx.getObjectValue().getIdOrThrow().internalID) % 7 + 1)
}

@Resolver("rating")
class ReviewScore : ReviewResolvers.Score() {
    override suspend fun resolve(ctx: Context): Double? = ctx.getObjectValue().getRatingOrThrow() * ctx.arguments.weight
}

@Resolver("rating reviewer { name }")
class ReviewVerdict : ReviewResolvers.Verdict() {
    override suspend fun batchResolve(contexts: List<Context>): List<FieldValue<String>> =
        contexts.each { ctx ->
            val review = ctx.getObjectValue()
            val rating = review.getRatingOrThrow()
            if (rating == 4) FieldValue.ofError(IllegalStateException("undecided")) else FieldValue.ofValue("$rating by ${review.getReviewerOrThrow()?.getNameOrThrow()}")
        }
}

@Resolver
class QueryBook : QueryResolvers.Book() {
    override suspend fun resolve(ctx: Context): Book? = ctx.ref(ctx.arguments.id)
}

@Resolver
class QueryBooks : QueryResolvers.Books() {
    override suspend fun resolve(ctx: Context): List<Book>? {
        fun describe(filter: BookFilter): String = listOf(
            show(filter.genre), show(filter.minPages), show(filter.text), show(filter.authorId),
            filter.any?.joinToString(",", "(", ")") { describe(it) }, filter.range?.let { "${it.from}..${it.to}" },
        ).joinToString("|")

        fun matches(filter: BookFilter, n: Int): Boolean = (filter.genre == null || filter.genre == genre(n)) &&
            (filter.minPages == null || n * 100L >= filter.minPages!!) &&
            (filter.text ?: "") in "Book $n" &&
            (filter.authorId == null || number(filter.authorId!!.internalID) == (n - 1) % AUTHORS + 1) &&
            (filter.any == null || filter.any!!.any { matches(it, n) }) &&
            (filter.range == null || (n >= filter.range!!.from && (filter.range!!.to == null || n <= filter.range!!.to!!)))

        val filter = ctx.arguments.filter
        ctx.log("Query.books ${filter?.let { describe(it) }} ${show(ctx.arguments.order)}")
        val books = (1..BOOKS).filter { filter == null || matches(filter, it) }
        return (if (ctx.arguments.order == Order.DESC) books.reversed() else books).map { ctx.bookRef(it) }
    }
}

@Resolver
class QueryRate : QueryResolvers.Rate() {
    override suspend fun resolve(ctx: Context): List<Review>? = ctx.arguments.ratings.map { review(ctx, it) }
}

@Resolver("id")
class AuthorBooks : AuthorResolvers.Books() {
    override suspend fun resolve(ctx: Context): List<Book?>? {
        val n = number(ctx.getObjectValue().getIdOrThrow().internalID)
        ctx.log("Author.books a$n ${show(ctx.arguments.genre)} ${ctx.arguments.limit}")
        require(ctx.arguments.limit >= 0) { "negative limit ${ctx.arguments.limit}" }
        val books = (1..BOOKS).filter { (it - 1) % AUTHORS + 1 == n || it % 5 == n }
        return books.filter { ctx.arguments.genre == null || genre(it) == ctx.arguments.genre }.take(ctx.arguments.limit).map { ctx.bookRef(it) }
    }
}

@Resolver("id books(limit: 20) { id }")
class AuthorBookCount : AuthorResolvers.BookCount() {
    override suspend fun batchResolve(contexts: List<Context>): List<FieldValue<Int>> =
        contexts.each { ctx ->
            val author = ctx.getObjectValue()
            val n = number(author.getIdOrThrow().internalID)
            ctx.log("Author.bookCount a$n")
            if (n == 5) FieldValue.ofError(IllegalStateException("cannot count a5")) else FieldValue.ofValue(author.getBooksOrThrow()!!.size)
        }
}

@Resolver(
    "books(limit: \$n, genre: \$g) { title }",
    variables = [Variable("n", fromArgument = "n"), Variable("g", fromArgument = "genre")]
)
class AuthorBookTitles : AuthorResolvers.BookTitles() {
    override suspend fun resolve(ctx: Context): List<String?>? = ctx.getObjectValue().getBooksOrThrow()?.map { it?.getTitleOrThrow() }
}

@Resolver("bookCount name")
class AuthorStats : AuthorResolvers.Stats() {
    override suspend fun resolve(ctx: Context) = StatsData(ctx.getObjectValue().getBookCountOrThrow(), ctx.getObjectValue().getNameOrThrow() ?: "-")
}

@Resolver("stats")
class AuthorStatLine : AuthorResolvers.StatLine() {
    override suspend fun resolve(ctx: Context): String? = ctx.getObjectValue().get<StatsData>("stats", StatsData::class)?.let { "${it.word}: ${it.books}" }
}

@Resolver
class QueryFind : QueryResolvers.Find() {
    override suspend fun resolve(ctx: Context): SearchResult? {
        val by = ctx.arguments.by
        ctx.log("Query.find ${show(by.author)} ${show(by.book)} ${show(by.name)} ${show(by.ids)}")
        by.author?.let { return ctx.ref(it) }
        by.book?.let { return ctx.ref(it) }
        by.name?.let { return Tip.Builder(ctx).text(it).build() }
        return Tip.Builder(ctx).text(show(by.ids)).build()
    }
}

@Resolver
class QueryFailItems : QueryResolvers.FailItems() {
    override suspend fun resolve(ctx: Context): List<Review?>? = ctx.arguments.kinds.map { kind ->
        when (kind) {
            0 -> null
            1 -> Review.Builder(ctx).code("no rating").build()
            2 -> Review.Builder(ctx).code("no text").rating(2).build()
            else -> review(ctx, kind)
        }
    }
}
