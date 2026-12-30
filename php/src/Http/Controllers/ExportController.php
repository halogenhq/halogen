<?php

declare(strict_types=1);

namespace Halogen\Http\Controllers;

use Halogen\Action\BoundAction;
use Halogen\Action\ExportAction;
use Halogen\Events\ExportDownloaded;
use Halogen\Export\Exporter;
use Halogen\Export\ExportQueue;
use Halogen\Export\ExportRun;
use Halogen\Export\Exports;
use Halogen\Export\Selection;
use Halogen\Export\Sheets;
use Halogen\Http\ActionAnswer;
use Halogen\Http\Catalog;
use Halogen\Http\Failure;
use Halogen\Http\PanelValidator;
use Halogen\Http\ResourceAccess;
use Halogen\Http\ResourceActions;
use Halogen\Notification;
use Halogen\PanelDefinition;
use Halogen\PanelResources;
use Halogen\Relations\ManagedResource;
use Halogen\Resource;
use Halogen\Schema\Status;
use Halogen\Support\Dispatch;
use Halogen\Tenancy\CurrentTenant;
use Halogen\Transfers\Origin;
use Halogen\Transfers\TransferFiles;
use Halogen\Transfers\TransferOptions;
use Halogen\Transfers\TransferThrottle;
use Illuminate\Container\Attributes\RouteParameter;
use Illuminate\Contracts\Cache\LockProvider;
use Illuminate\Contracts\Cache\Repository;
use Illuminate\Contracts\Encryption\Encrypter;
use Illuminate\Database\Eloquent\Model;
use Illuminate\Http\Request;
use Illuminate\Support\Facades\Auth;
use Illuminate\Support\Facades\URL;
use Illuminate\Support\Str;
use Illuminate\Support\Traits\Localizable;
use Inertia\Inertia;
use RuntimeException;
use Symfony\Component\HttpFoundation\Response;

/** @internal */
final readonly class ExportController
{
    use AnswersTransfers;
    use Localizable;

    private const int PER_MINUTE = 10;

    private const int LINK_MINUTES = 5;

    // Two clicks on Export, or a request that a browser sends again, start one.
    private const int START_SECONDS = 10;

    /** @var \Halogen\Resource<Model> */
    private Resource $resource;

    public function __construct(
        PanelResources $resources,
        private PanelDefinition $panel,
        private CurrentTenant $tenant,
        private ResourceAccess $access,
        private ResourceActions $actions,
        private Exports $exports,
        private Sheets $sheets,
        private Repository $cache,
        private Encrypter $encrypter,
        #[RouteParameter('resource')] string $resource,
    ) {
        $this->resource = $resources->get($resource);
    }

    public function store(Request $request, TransferThrottle $throttle, TransferOptions $options, PanelValidator $validator, ExportQueue $queue, ActionAnswer $answer): Response
    {
        Failure::keepsStatus($request);
        $exporter = $this->exporter();
        Failure::followsDefault($request);
        $throttle->attempt('export', self::PER_MINUTE);
        $asked = $this->asked($request, $options, $validator, $exporter->options);
        $format = Exports::format($exporter, $asked);
        $sheet = $this->sheets->of($this->resource, $exporter)->choose($asked->columns);
        if ($this->exports->isStale($this->resource, $asked)) {
            return $this->back($answer, Notification::make(Catalog::current()->message('bulk_actions.stale_list'))->status(Status::Danger));
        }
        $origin = Origin::of($this->panel, $this->resource, $this->tenant);
        // Its user finds a file that the queue wrote under the bell alone.
        $isQueueable = $this->panel->notifications->isStored;
        $isWaitedFor = ! $isQueueable || ! $exporter->isQueued && $format->isStreamed();
        if ($isWaitedFor && $this->exports->keys($this->resource, $asked, $exporter->maxRows + 1)->count() <= $exporter->maxRows) {
            return Inertia::location($this->pend($origin, $asked));
        }
        if (! $isQueueable) {
            return $this->back($answer, Notification::make(Catalog::current()->message('exports.too_many_rows.title'))
                ->status(Status::Danger)
                ->body(Catalog::current()->message('exports.too_many_rows.body', ['rows' => $this->exports->count($this->resource, $asked), 'max' => $exporter->maxRows])));
        }
        $store = $this->cache->getStore();
        if (! $store instanceof LockProvider || $store->lock('halogen-export:'.hash('sha256', serialize([$origin, $asked])), self::START_SECONDS)->get()) {
            $queue->start(new ExportRun((string) Str::ulid(), $origin, $this->slug(), $asked, $sheet->names(), $format->id(), $format->extension(), $exporter->jobTimeout(), $exporter->fileDisk), $this->resource->navigationLabel());
        }

        return $answer->back($this->resource);
    }

    /** The file that `store()` left for the browser, which visits its link once. */
    public function stream(Request $request, string $token): Response
    {
        abort_unless($request->hasValidSignature(absolute: false), 403);
        $exporter = $this->exporter();
        $origin = Origin::of($this->panel, $this->resource, $this->tenant);
        $asked = $this->claim($origin, $token);
        $format = Exports::format($exporter, $asked);
        $sheet = $this->sheets->of($this->resource, $exporter)->choose($asked->columns);
        $keys = array_values($this->exports->keys($this->resource, $asked, $exporter->maxRows)->all());
        $name = "{$this->fileName()}.{$format->extension()}";
        $this->downloaded($name);

        // The panel's own locale ends with its middleware, before the browser reads the file.
        return response()->streamDownload(fn () => $this->withLocale($origin->locale, function () use ($exporter, $format, $sheet, $asked, $keys, $origin): void {
            // A long-lived worker answers its next request in the same process.
            $limit = (int) ini_get('max_execution_time');
            set_time_limit($exporter->downloadTimeout());
            try {
                $format->write(fopen('php://output', 'w') ?: throw new RuntimeException('PHP has no output to write the file to.'), $sheet->exported(), $this->exports->rows($this->resource, $exporter, $sheet, $asked, $keys, $origin->timezone));
            } finally {
                set_time_limit($limit);
            }
        }), $name, ['Content-Type' => $format->contentType(), 'Cache-Control' => 'no-store, private']);
    }

    /** A file that the queue wrote, for the user who asked for it alone. */
    public function show(string $file): Response
    {
        $exporter = $this->exporter();
        [$id, $extension] = explode('.', $file, 2);
        $format = array_find($exporter->formats, fn ($format): bool => $format->extension() === $extension) ?? abort(404);
        TransferFiles::refuseExpired($this->panel, $id);
        $files = (new TransferFiles($this->panel, $exporter->fileDisk))->disk();
        $path = Origin::of($this->panel, $this->resource, $this->tenant)->directory()."/{$file}";
        abort_unless($files->exists($path), 404);
        $name = "{$this->fileName()}.{$extension}";
        $this->downloaded($name);

        return $files->download($path, $name, ['Content-Type' => $format->contentType(), 'Cache-Control' => 'no-store, private']);
    }

    private function exporter(): Exporter
    {
        $exporter = $this->access->exporter($this->resource) ?? abort(404);
        abort_unless($this->actions->offers($this->resource, ExportAction::class), 403);

        return $exporter;
    }

    private function asked(Request $request, TransferOptions $options, PanelValidator $validator, ?BoundAction $dialog): Selection
    {
        $most = $this->resource->resolveTable()->maxSelectableRecords;
        /** @var array{query?: string|null, columns?: list<string>|null, format?: string|null, keys?: list<string>|null, except?: list<string>|null} $sent */
        $sent = $validator->make($request->request->all(), [
            'query' => 'nullable|string|max:8192',
            'columns' => 'nullable|array|list|max:1000',
            'columns.*' => 'string',
            'format' => 'nullable|string',
            'keys' => "nullable|array|list|max:{$most}",
            'keys.*' => 'string',
            'except' => "nullable|array|list|max:{$most}",
            'except.*' => 'string',
        ])->validate();

        return new Selection(
            ltrim($sent['query'] ?? '', '?'),
            $sent['columns'] ?? null,
            $sent['format'] ?? null,
            $sent['keys'] ?? null,
            $sent['except'] ?? [],
            $options->chosen($this->resource, $dialog, $request->request->all()['options'] ?? null),
        );
    }

    private function pend(Origin $origin, Selection $asked): string
    {
        $token = Str::random(40);
        $this->cache->put(self::key($token), $this->encrypter->encrypt(['origin' => $origin, 'asked' => $asked]), now()->addMinutes(self::LINK_MINUTES));
        [$name, $parameters] = $origin->route($this->slug(), 'exports.stream', ['token' => $token]);

        return URL::temporarySignedRoute($name, now()->addMinutes(self::LINK_MINUTES), $parameters, absolute: false);
    }

    private function claim(Origin $origin, string $token): Selection
    {
        $kept = $this->cache->get(self::key($token));
        abort_unless(is_string($kept), 404);
        /** @var array{origin: Origin, asked: Selection} $pending */
        $pending = $this->encrypter->decrypt($kept);
        abort_unless($pending['origin']->directory() === $origin->directory(), 404);
        // Of two visits at once, one alone adds it.
        abort_unless($this->cache->add(self::key($token).':claimed', true, now()->addMinutes(self::LINK_MINUTES)), 404);
        $this->cache->forget(self::key($token));

        return $pending['asked'];
    }

    private static function key(string $token): string
    {
        return 'halogen-export-stream:'.hash('sha256', $token);
    }

    private function back(ActionAnswer $answer, Notification $toast): Response
    {
        $toast->send();

        return $answer->back($this->resource);
    }

    private function downloaded(string $file): void
    {
        Dispatch::event(new ExportDownloaded($this->panel->id, ManagedResource::classOf($this->resource), Auth::id(), $file));
    }
}
