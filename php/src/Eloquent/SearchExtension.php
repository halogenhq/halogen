<?php

declare(strict_types=1);

namespace Halogen\Eloquent;

use Halogen\Http\PageResource;
use Halogen\Resource;
use Halogen\Schema\SearchMode;
use Halogen\Table\Column as TableColumn;
use Illuminate\Database\Eloquent\Model;
use Throwable;

/**
 * PostgreSQL's `unaccent`, which a search that leaves accents aside calls.
 *
 * @internal
 */
final class SearchExtension
{
    /**
     * @param  array<\Halogen\Resource<Model>>  $resources
     * @return list<string> Once for each connection that lacks it.
     */
    public static function problems(array $resources): array
    {
        $problems = [];
        foreach ($resources as $resource) {
            if ($resource instanceof PageResource || $resource->recordStore() !== null) {
                continue;
            }
            $connection = (new ($resource->model()))->getConnection();
            $name = (string) $connection->getName();
            if (isset($problems[$name]) || $connection->getDriverName() !== 'pgsql' || ! self::isNeededBy($resource)) {
                continue;
            }
            // Null too where the extension lies in a schema outside the connection's search path.
            $problems[$name] = $connection->scalar("select to_regprocedure('unaccent(text)')") === null
                ? "The search of the [{$resource->slug()}] list needs PostgreSQL's `unaccent` extension, which the database of the [{$name}] connection lacks: run `CREATE EXTENSION unaccent` in a migration, or ask whoever runs the database to. If it is there in another schema, add that schema to the connection's `search_path`."
                : null;
        }

        return array_values(array_filter($problems));
    }

    /** @param \Halogen\Resource<Model> $resource */
    private static function isNeededBy(Resource $resource): bool
    {
        try {
            $table = $resource->resolveTable();
        } catch (Throwable) {
            // A table that throws has a problem of its own.
            return false;
        }
        $searched = [...$table->searchable, ...array_merge(...array_map(fn (TableColumn $column): array => $column->searchColumns(), $table->columns))];

        // An engine searches nothing in the database, and the application's own function folds the text of a trigram index.
        return ! in_array($table->searchMode, [SearchMode::Engine, SearchMode::Trigram], true)
            && array_any($searched, fn (Column|RelatedColumn $column): bool => ! $column->isExact);
    }
}
