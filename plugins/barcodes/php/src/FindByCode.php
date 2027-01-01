<?php

declare(strict_types=1);

namespace Halogen\Barcodes;

use Halogen\RecordLinks;
use Illuminate\Database\Eloquent\Model;
use Illuminate\Http\JsonResponse;
use Illuminate\Http\Request;

/** @internal Answers the records that have a code and a page that the user may open. */
final readonly class FindByCode
{
    /** How many records of one column the answer has at most. */
    private const int MOST = 20;

    public function __construct(private Barcodes $plugin, private RecordLinks $links) {}

    public function __invoke(Request $request): JsonResponse
    {
        $code = $request->input('code');
        $codes = is_string($code) ? self::twins(trim($code)) : [];
        $found = [];
        foreach ($codes === [] ? [] : $this->plugin->lookups as [$column, $resource]) {
            // A database may take a code for one in another case, which this tells apart.
            $keys = app($resource)->scopedQuery()->whereIn($column->name(), $codes)->limit(self::MOST)->get()
                ->filter(fn (Model $record): bool => in_array($record->getAttribute($column->name()), $codes, true))
                ->modelKeys();
            foreach ($this->links->of($column->model(), $keys) as $link) {
                if ($link->url !== null) {
                    $found[$link->url] = ['title' => $link->title, 'label' => $link->modelLabel, 'url' => $link->url];
                }
            }
        }

        return response()->json(['records' => array_values($found)]);
    }

    /**
     * The code, and the other way to write it: a UPC-A is the EAN-13 that starts with 0, and scanners send either.
     *
     * @return list<string>
     */
    private static function twins(string $code): array
    {
        return match (true) {
            $code === '' || strlen($code) > 2331 => [],
            preg_match('/^0[0-9]{12}$/D', $code) === 1 => [$code, substr($code, 1)],
            preg_match('/^[0-9]{12}$/D', $code) === 1 => [$code, "0{$code}"],
            default => [$code],
        };
    }
}
