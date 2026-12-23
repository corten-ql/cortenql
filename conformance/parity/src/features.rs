//! Selective resolvers of fields.
use crate::authors::author_ref;
use crate::support::*;

pub(crate) fn part(ctx: &Context, n: i32) -> Result<Part> {
    let inner = if n > 1 { Some(part(ctx, n - 1)?) } else { None };
    Part::builder(ctx).name(format!("Part {n}")).size(n * 10).inner(inner).build()
}

field!(FeatureHeading, feature::Heading, object("name weight"), |ctx| {
    let it = ctx.object_value().await?;
    Ok(Some(format!("{}={}", it.name_or_throw()?, it.weight_or_throw()?.show())))
});

field!(PartBig, part::Big, object("size inner { size }"), |ctx| {
    let it = ctx.object_value().await?;
    let inner = it.inner_or_throw()?.map(|it| it.size_or_throw()).transpose()?.flatten();
    Ok(Some(it.size_or_throw()?.unwrap() + inner.unwrap_or(0) > 20))
});

field!(QueryFeature, query::Feature, |ctx| {
    let selections = ctx.selections();
    let full = !req(&ctx).runs_again;
    let n = ctx.arguments().n()?;
    log(&ctx, format!("Query.feature {n} {} {}", fields(&selections), fields(&ctx.owned_selections()?)));
    if n == 0 {
        return Ok(None);
    }
    if n >= 9 {
        return state(format!("no feature {n}"));
    }
    let mut feature = Feature::builder(&ctx);
    if full || selections.contains(feature::Name)? {
        feature = feature.name(format!("Feature {n}"));
    }
    if full || selections.contains(feature::Weight)? {
        feature = feature.weight(n);
    }
    if full || selections.contains(feature::Lead)? {
        feature = feature.lead(author_ref(&ctx, n)?);
    }
    if full || selections.contains(feature::Part)? {
        feature = feature.part(part(&ctx, n)?);
    }
    if full || selections.contains(feature::Parts)? {
        feature = feature.parts((1..=n).map(|it| part(&ctx, it)).collect::<Result<Vec<_>>>()?);
    }
    feature.build().map(Some)
});

field!(QueryFeatures, query::Features, |ctx| {
    let selections = ctx.selections();
    let full = !req(&ctx).runs_again;
    log(&ctx, format!("Query.features {} {}", ctx.arguments().n()?, fields(&selections)));
    let mut features = vec![];
    for n in 1..=ctx.arguments().n()? {
        let mut feature = Feature::builder(&ctx);
        if full || selections.contains(feature::Name)? {
            feature = feature.name(format!("Feature {n}"));
        }
        if full || selections.contains(feature::Weight)? {
            feature = feature.weight(n);
        }
        if full || selections.contains(feature::Lead)? {
            feature = feature.lead(author_ref(&ctx, n)?);
        }
        if full || selections.contains(feature::Part)? {
            let inner = selections.selection_set_for(feature::Part)?;
            let mut it = Part::builder(&ctx);
            if full || inner.contains(part::Name)? {
                it = it.name(format!("P{n}"));
            }
            if full || inner.contains(part::Size)? {
                it = it.size(n * 10);
            }
            if full || inner.contains(part::Inner)? {
                it = it.inner(if n == 1 { None } else { Some(part(&ctx, n - 1)?) });
            }
            feature = feature.part(it.build()?);
        }
        if full || selections.contains(feature::Parts)? {
            feature = feature.parts((1..=n).map(|it| part(&ctx, it)).collect::<Result<Vec<_>>>()?);
        }
        features.push(feature.build()?);
    }
    Ok(Some(features))
});

field!(QueryPlainFeature, query::PlainFeature, |ctx| {
    let n = ctx.arguments().n()?;
    let feature = Feature::builder(&ctx).name(format!("Plain {n}")).weight(n).lead(author_ref(&ctx, n)?);
    feature.part(part(&ctx, 2)?).parts(vec![part(&ctx, 1)?, part(&ctx, 3)?]).build().map(Some)
});
