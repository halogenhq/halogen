<?php

declare(strict_types=1);

namespace Halogen\Http;

use Halogen\Action\ActionResult;
use Halogen\Action\BoundAction;
use Halogen\PanelResources;
use Halogen\Resource;
use Halogen\Runs\ActionFiles;
use Illuminate\Database\Eloquent\Model;
use Illuminate\Http\RedirectResponse;
use Illuminate\Http\Request;
use Inertia\Inertia;
use LogicException;
use Symfony\Component\HttpFoundation\Response;

/**
 * Where a run leaves the user.
 *
 * @internal
 */
final readonly class ActionAnswer
{
    public function __construct(private PanelResources $resources, private Undos $undos, private ActionFiles $files) {}

    /**
     * What a run in the request leads to, whose file the page opens or downloads once the user is back on it.
     *
     * @param  \Halogen\Resource<Model>  $resource
     */
    public function ran(Request $request, Resource $resource, BoundAction $action, ?ActionResult $result, ?UndoLog $undo = null, ?Model $record = null): Response
    {
        if ($result?->download === null || ! ($action->own()->isDownload ?? false)) {
            return $this->of($request, $resource, $result, $undo, $record);
        }
        $this->files->flash($resource, $action, $result->download);

        return $this->back($resource);
    }

    /**
     * @param  \Halogen\Resource<Model>  $resource
     * @param  UndoLog|null  $undo  What takes the run back, for an action that offers it.
     * @param  Model|null  $record  The one that it ran on.
     */
    public function of(Request $request, Resource $resource, ?ActionResult $result, ?UndoLog $undo = null, ?Model $record = null): Response
    {
        if ($result?->download !== null) {
            throw new LogicException('The action answered with a download: call downloads() in its definition.');
        }
        $url = $result?->redirect;
        if ($url !== null && ! SafeUrl::isSafe($url)) {
            throw new LogicException("An action can't lead to [{$url}]: only to a relative URL, or one whose scheme is http, https, mailto or tel.");
        }
        if ($result?->revealed !== null) {
            if ($result->isExternal && ! $result->opensInNewTab) {
                throw new LogicException('An action can\'t reveal values and leave the panel, whose page shows them: call openInNewTab().');
            }
            Inertia::flash('revealedValues', json_decode(json_encode($result->revealed->toSchema(), JSON_THROW_ON_ERROR), true));
        }
        $toast = $undo === null ? $result?->notification : $this->undos->offer($resource, $result?->notification, $undo, isOfOne: $record !== null);
        if ($result?->undo !== null) {
            $toast = $this->undos->offerAction($resource, $toast, $result->undo, $record ?? throw new LogicException("{$result->undo} undoes a run on one record, and this one ran on none, or on many."));
        }
        $toast?->send();
        if ($url === null) {
            return $this->back($resource);
        }
        if ($result->opensInNewTab) {
            Inertia::flash('openUrl', $url);

            return $this->back($resource);
        }

        return $result->isExternal ? Inertia::location($url) : redirect(self::keepQuery($request, $url));
    }

    /**
     * The file of a run that downloads, or the toast that says why it made none.
     *
     * @param  \Halogen\Resource<Model>  $resource
     */
    public function file(Request $request, Resource $resource, BoundAction $action, ?ActionResult $result, ?Model $record = null): Response
    {
        if ($result?->download !== null) {
            return $result->download;
        }

        return $result?->notification === null
            ? throw new LogicException("[{$action->name}] answered without a file: return ActionResult::download(), or a toast that says why.")
            : $this->of($request, $resource, $result, record: $record);
    }

    /** @param \Halogen\Resource<Model> $resource */
    public function back(Resource $resource): RedirectResponse
    {
        return redirect()->back(fallback: $this->resources->url($resource, 'index'));
    }

    /**
     * The URL with the query of the page that the run started on, where that is the page itself, so that a list keeps its
     * filters. The modals that a query opens stay out.
     */
    public static function keepQuery(Request $request, string $url): string
    {
        $from = parse_url((string) $request->headers->get('referer'));
        $path = (string) parse_url($url, PHP_URL_PATH);
        if (! is_array($from) || str_contains($url, '?') || str_contains($url, '#') || ($from['path'] ?? null) !== $path) {
            return $url;
        }
        parse_str($from['query'] ?? '', $query);
        $query = http_build_query(array_diff_key($query, ['create' => 1, 'edit' => 1]));

        return $query === '' ? $url : "{$url}?{$query}";
    }
}
