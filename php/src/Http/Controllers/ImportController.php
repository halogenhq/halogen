<?php

declare(strict_types=1);

namespace Halogen\Http\Controllers;

use Halogen\Http\ActionAnswer;
use Halogen\Http\Catalog;
use Halogen\Http\Failure;
use Halogen\Http\ResourceAccess;
use Halogen\Imports\ImportedFile;
use Halogen\Imports\Importer;
use Halogen\Imports\ImportQueue;
use Halogen\Imports\ImportRun;
use Halogen\Imports\Imports;
use Halogen\Imports\OfferedColumn;
use Halogen\Notification;
use Halogen\PanelDefinition;
use Halogen\PanelResources;
use Halogen\Relations\ManagedResource;
use Halogen\Resource;
use Halogen\Schema\Status;
use Halogen\Support\Csv;
use Halogen\Tenancy\CurrentTenant;
use Halogen\Transfers\Origin;
use Halogen\Transfers\TransferFiles;
use Halogen\Transfers\TransferOptions;
use Halogen\Transfers\TransferThrottle;
use Illuminate\Container\Attributes\RouteParameter;
use Illuminate\Database\Eloquent\Model;
use Illuminate\Http\Request;
use Illuminate\Support\Str;
use Symfony\Component\HttpFoundation\Response;

/** @internal */
final readonly class ImportController
{
    use AnswersTransfers;

    private const int PER_MINUTE = 5;

    /** @var \Halogen\Resource<Model> */
    private Resource $resource;

    public function __construct(
        PanelResources $resources,
        private PanelDefinition $panel,
        private CurrentTenant $tenant,
        private ResourceAccess $access,
        private Imports $imports,
        #[RouteParameter('resource')] string $resource,
    ) {
        $this->resource = $resources->get($resource);
    }

    public function store(Request $request, TransferThrottle $throttle, TransferOptions $options, ImportQueue $queue, ActionAnswer $answer): Response
    {
        Failure::keepsStatus($request);
        $importer = $this->importer();
        Failure::followsDefault($request);
        $throttle->attempt('import', self::PER_MINUTE);
        $chosen = $options->chosen($this->resource, $importer->options, self::sentOptions($request));
        $file = ImportedFile::read($request->file('file'), $importer);
        $columns = $this->imports->columns($this->resource, $importer);
        $mapping = $request->request->all()['mapping'] ?? [];
        $positions = $file->map($columns, is_array($mapping) ? $mapping : []);
        $sensitive = array_map(fn (OfferedColumn $column): ?int => $column->column->isSensitive ? $positions[$column->name] ?? null : null, $columns);
        $queue->start(new ImportRun(
            (string) Str::ulid(),
            Origin::of($this->panel, $this->resource, $this->tenant),
            $this->slug(),
            ManagedResource::classOf($this->resource),
            $file->header,
            $positions,
            array_values(array_filter($sensitive, is_int(...))),
            count($file->rows),
            $importer->chunkSize,
            $chosen,
            $importer->fileDisk,
        ), $file->rows, $this->resource->navigationLabel());
        Notification::make(Catalog::current()->message('imports.queued.title'))->body(Catalog::current()->choice('imports.queued.body', count($file->rows)))->send();

        return $answer->back($this->resource);
    }

    /** Resumes an import of the user's that stopped, after the rows that it wrote. */
    public function retry(Request $request, TransferThrottle $throttle, ImportQueue $queue, ActionAnswer $answer, string $import): Response
    {
        Failure::keepsStatus($request);
        $importer = $this->importer();
        abort_unless(Str::isUlid($import), 404);
        $throttle->attempt('import', self::PER_MINUTE);
        $isResumed = $queue->retry(Origin::of($this->panel, $this->resource, $this->tenant), $import, $importer->fileDisk, $this->resource->navigationLabel());
        $message = $isResumed ? 'imports.retried' : 'imports.not_resumed';
        Notification::make(Catalog::current()->message("{$message}.title"))->body(Catalog::current()->message("{$message}.body"))->status($isResumed ? Status::Info : Status::Warning)->send();

        return $answer->back($this->resource);
    }

    /** A file whose headers the import reads by themselves. */
    public function example(): Response
    {
        $columns = $this->imports->columns($this->resource, $this->importer());

        return $this->csv(Csv::text([
            array_map(fn (OfferedColumn $column): string => $column->label, $columns),
            array_map(fn (OfferedColumn $column): string => $column->column->example ?? '', $columns),
        ]), 'example');
    }

    /** The rows that failed, for the user whose import they are of alone. */
    public function failures(string $import): Response
    {
        $importer = $this->importer();
        TransferFiles::refuseExpired($this->panel, $import);
        $files = (new TransferFiles($this->panel, $importer->fileDisk))->disk();
        $path = ImportRun::failures(Origin::of($this->panel, $this->resource, $this->tenant), $import);
        abort_unless($files->exists($path), 404);

        return $this->csv((string) $files->get($path), 'failures');
    }

    private function importer(): Importer
    {
        return $this->access->importer($this->resource) ?? abort(404);
    }

    /** A request with a file is a form, which holds the options as JSON. */
    private static function sentOptions(Request $request): mixed
    {
        $sent = $request->request->all()['options'] ?? null;
        if ($sent === null || $sent === '') {
            return [];
        }
        $options = is_string($sent) ? json_decode($sent, true) : null;
        abort_unless(is_array($options), 400);

        return $options;
    }

    private function csv(string $text, string $of): Response
    {
        return response($text, 200, [
            'Content-Type' => 'text/csv; charset=utf-8',
            'Content-Disposition' => "attachment; filename=\"{$this->fileName()}-{$of}.csv\"",
            'Cache-Control' => 'no-store, private',
        ]);
    }
}
