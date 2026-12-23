<?php

declare(strict_types=1);

namespace Halogen\Ai\Tools;

use Halogen\Http\Catalog;
use Halogen\Http\RecordQuery;
use Halogen\Http\RecordValues;
use Halogen\Http\ResourceAccess;
use Halogen\Records\Exposed;
use Halogen\Resource;
use Illuminate\Database\Eloquent\Model;

/**
 * What the user is asked before a call that waits for their yes.
 *
 * @internal
 */
final readonly class Questions
{
    // How many records a question names.
    private const int NAMED = 3;

    public function __construct(private RecordValues $values, private ResourceAccess $access) {}

    public function run(string $label): string
    {
        return Catalog::current()->message('ai.proposals.run', ['action' => $label]);
    }

    /** @param string $place Whose relation the record is unlinked from. */
    public function record(string $label, string $title, string $place = ''): string
    {
        return Catalog::current()->message('ai.proposals.record', ['action' => $label, 'record' => self::quoted($title).$place]);
    }

    /**
     * @param  \Halogen\Resource<Model>  $of
     * @param  Exposed|null  $at  Who names the records, or null to name them by their keys.
     * @param  list<string>  $keys
     */
    public function records(Resource $of, ?Exposed $at, string $label, array $keys, string $place = ''): string
    {
        $titles = array_map(function (string $key) use ($of, $at): string {
            $record = $at === null ? null : RecordQuery::ofRoute($of, $key)->first();

            return self::quoted($at === null || $record === null || $at->representation() !== null || ! $this->access->allows($at->resource, 'view', $record) ? $key : $this->values->title($at->resource, $record) ?? $key);
        }, array_slice($keys, 0, self::NAMED));
        if (count($keys) === 1) {
            return Catalog::current()->message('ai.proposals.record', ['action' => $label, 'record' => $titles[0].$place]);
        }
        $named = implode(', ', $titles);
        $more = count($keys) - count($titles);
        if ($more > 0) {
            $named = Catalog::current()->message('bulk_actions.records_and_more', ['records' => $named, 'more' => $more]);
        }

        return Catalog::current()->choice('ai.proposals.records', count($keys), ['action' => $label, 'label' => $of->pluralModelLabel(), 'records' => $named.$place]);
    }

    public static function quoted(string $title): string
    {
        return "“{$title}”";
    }
}
