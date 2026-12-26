<?php

declare(strict_types=1);

namespace Halogen\Http\Controllers;

use Closure;
use Halogen\Http\Catalog;
use Halogen\Http\ClosureRule;
use Halogen\Http\ListTable;
use Halogen\Http\ListTables;
use Halogen\Http\ListViews;
use Halogen\Http\ResourceAccess;
use Halogen\Notification;
use Halogen\PanelResources;
use Halogen\Resource;
use Halogen\Schema\Status;
use Illuminate\Container\Attributes\RouteParameter;
use Illuminate\Database\Eloquent\Model;
use Illuminate\Http\RedirectResponse;
use Illuminate\Http\Request;
use Illuminate\Support\Facades\Validator;
use Illuminate\Translation\PotentiallyTranslatedString;

/** @internal */
final readonly class SavedViewController
{
    /** @var \Halogen\Resource<Model> */
    private Resource $resource;

    private ListTable $table;

    public function __construct(private ListViews $views, private ResourceAccess $access, private PanelResources $resources, ListTables $tables, #[RouteParameter('resource')] string $resource)
    {
        $this->resource = $resources->get($resource);
        $access->authorize($this->resource, 'viewAny');
        $this->table = $tables->of($this->resource);
        abort_unless($views->isKept($this->table), 404);
    }

    public function store(Request $request): RedirectResponse
    {
        $sent = $this->sent($request, 'required');
        $this->views->create($this->resource, $this->values(['query' => null, 'layout' => null, ...$sent]));

        return $this->done('saved_views.saved');
    }

    public function update(Request $request, string $view): RedirectResponse
    {
        $this->views->update($this->resource, $view, $this->values($this->sent($request, 'filled')));

        return $this->done('saved_views.updated');
    }

    public function destroy(string $view): RedirectResponse
    {
        $this->views->delete($this->resource, $view);

        return $this->done('saved_views.deleted');
    }

    /** @return array<string, mixed> */
    private function sent(Request $request, string $presence): array
    {
        $sent = $request->request->all();
        $sent = is_string($sent['name'] ?? null) ? ['name' => trim($sent['name'])] + $sent : $sent;

        /** @var array<string, mixed> */
        return Validator::make($sent, ClosureRule::in([
            'name' => [$presence, 'string', 'max:255'],
            'query' => ['nullable', 'string', 'max:'.ListViews::MAX_QUERY],
            'layout' => ['nullable', /** @param Closure(string): PotentiallyTranslatedString $fail */ function (string $attribute, mixed $value, Closure $fail): void {
                if (ListViews::layout($value) === null) {
                    $fail(Catalog::current()->message('saved_views.invalid_layout'));
                }
            }],
            'shared' => ['boolean:strict'],
            'isDefault' => ['boolean:strict'],
        ]))->validate();
    }

    /**
     * @param  array<string, mixed>  $sent
     * @return array<string, mixed>
     */
    private function values(array $sent): array
    {
        if (($sent['shared'] ?? false) === true) {
            $this->access->authorize($this->resource, 'shareViews');
        }

        return [
            ...array_intersect_key($sent, ['name' => true, 'shared' => true]),
            ...(array_key_exists('isDefault', $sent) ? ['is_default' => $sent['isDefault']] : []),
            // A view keeps its layout beside its query, so that a new query without one leaves the viewer's.
            ...(array_key_exists('query', $sent) ? ['state' => $this->views->state($this->table, $sent['query'], ListViews::layout($sent['layout'] ?? null))] : []),
        ];
    }

    private function done(string $message): RedirectResponse
    {
        Notification::make(Catalog::current()->message($message))->status(Status::Success)->send();

        return redirect()->back(fallback: $this->resources->url($this->resource, 'index'));
    }
}
