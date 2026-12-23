<?php

declare(strict_types=1);

namespace Halogen\Tests\Fixtures\Gazette;

use Halogen\Tests\Fixtures\Newsroom\Article;
use Illuminate\Database\Eloquent\Attributes\Table;
use Illuminate\Database\Eloquent\Attributes\Unguarded;
use Illuminate\Database\Eloquent\Collection;
use Illuminate\Database\Eloquent\Model;

/** What an article holds in no column of its own. */
#[Table('article_extras', timestamps: false)]
#[Unguarded]
final class Extra extends Model
{
    /**
     * @param  Collection<int, Article>  $articles
     * @return array<int, list<string>>
     */
    public static function of(Collection $articles, string $kind): array
    {
        $values = [];
        foreach (self::query()->whereIn('article_id', $articles->modelKeys())->where('kind', $kind)->orderBy('id')->get() as $extra) {
            $values[$extra->article_id][] = $extra->value;
        }

        return $values;
    }

    /** @param list<string> $values */
    public static function put(Article $article, string $kind, array $values): void
    {
        self::query()->where('article_id', $article->id)->where('kind', $kind)->delete();
        foreach ($values as $value) {
            self::query()->create(['article_id' => $article->id, 'kind' => $kind, 'value' => $value]);
        }
    }
}
