<?php

declare(strict_types=1);

namespace Halogen\Http\Controllers;

use Halogen\ActivityLog\ActivityExport;
use Halogen\ActivityLog\ActivityListing;
use Halogen\ActivityLog\ActivityResource;
use Halogen\Events\ExportDownloaded;
use Halogen\Export\Exporter;
use Halogen\Export\Exports;
use Halogen\Export\Selection;
use Halogen\Http\Answers;
use Halogen\Http\Failure;
use Halogen\Http\PanelValidator;
use Halogen\I18n\Timezone;
use Halogen\PanelDefinition;
use Halogen\Support\Dispatch;
use Halogen\Tenancy\CurrentTenant;
use Halogen\Transfers\TransferThrottle;
use Illuminate\Http\Request;
use Illuminate\Support\Facades\Auth;
use Illuminate\Support\Facades\URL;
use Illuminate\Support\Traits\Localizable;
use Inertia\Inertia;
use RuntimeException;
use Symfony\Component\HttpFoundation\Response;

/** @internal */
final readonly class ActivityExportController
{
    use Localizable;

    public function __construct(private PanelDefinition $panel, private Answers $answers) {}

    public function store(Request $request, TransferThrottle $throttle, PanelValidator $validator, CurrentTenant $tenant): Response
    {
        Failure::keepsStatus($request);
        $this->authorize();
        Failure::followsDefault($request);
        $throttle->attempt('export', ExportController::PER_MINUTE);
        $asked = self::asked($validator, $request->request->all());
        Exports::format(Exporter::make(), $asked);
        ActivityExport::sheet()->choose($asked->columns);
        $owner = $tenant->get();

        return Inertia::location(URL::temporarySignedRoute("halogen.{$this->panel->id}.activity.exports.stream", now()->addMinutes(ExportController::LINK_MINUTES), [
            ...($owner === null ? [] : ['tenant' => $this->panel->tenancy->keyOf($owner)]),
            'query' => $asked->query,
            'columns' => $asked->columns,
            'format' => $asked->format,
        ], absolute: false));
    }

    /** The link has all that the dialog sent, so the log is read for whoever opens it. */
    public function stream(Request $request, PanelValidator $validator, ActivityListing $listing): Response
    {
        abort_unless($request->hasValidSignature(absolute: false), 403);
        $this->authorize();
        $asked = self::asked($validator, $request->query->all());
        $exporter = Exporter::make();
        $format = Exports::format($exporter, $asked);
        $sheet = ActivityExport::sheet()->choose($asked->columns);
        $rows = $listing->exported(Request::create("/?{$asked->query}"), $sheet, Timezone::current());
        $name = ActivityResource::SLUG.".{$format->extension()}";
        Dispatch::event(new ExportDownloaded($this->panel->id, ActivityResource::class, Auth::id(), $name));

        // The panel's own locale ends with its middleware, before the browser reads the file.
        $locale = app()->getLocale();

        return response()->streamDownload(fn () => $this->withLocale($locale, function () use ($exporter, $format, $sheet, $rows): void {
            // A long-lived worker answers its next request in the same process.
            $limit = (int) ini_get('max_execution_time');
            set_time_limit($exporter->downloadTimeout());
            try {
                $format->write(fopen('php://output', 'w') ?: throw new RuntimeException('PHP has no output to write the file to.'), $sheet->exported(), $rows);
            } finally {
                set_time_limit($limit);
            }
        }), $name, ['Content-Type' => $format->contentType(), 'Cache-Control' => 'no-store, private']);
    }

    private function authorize(): void
    {
        foreach ([$this->panel->activityLog?->ability, $this->panel->activityLog?->exportAbility] as $ability) {
            $this->answers->inspect($ability ?? abort(404))->authorize();
        }
    }

    /** @param array<mixed> $sent */
    private static function asked(PanelValidator $validator, array $sent): Selection
    {
        /** @var array{query?: string|null, columns?: list<string>|null, format?: string|null} $asked */
        $asked = $validator->make($sent, [
            'query' => 'nullable|string|max:8192',
            'columns' => 'nullable|array|list|max:1000',
            'columns.*' => 'string',
            'format' => 'nullable|string',
        ])->validate();

        return new Selection(ltrim($asked['query'] ?? '', '?'), $asked['columns'] ?? null, $asked['format'] ?? null, null, [], []);
    }
}
