<?php

declare(strict_types=1);

namespace Halogen\Runs;

use Halogen\Action\BoundAction;
use Halogen\Files\FileLinks;
use Halogen\Files\FileStorage;
use Halogen\Http\Catalog;
use Halogen\Http\RecordQuery;
use Halogen\Http\ResourceAccess;
use Halogen\NotificationAction;
use Halogen\PanelDefinition;
use Halogen\Resource;
use Halogen\Schema\Absent;
use Halogen\Schema\FileDetails;
use Halogen\Tenancy\CurrentTenant;
use Halogen\Transfers\Origin;
use Halogen\Transfers\PanelSession;
use Halogen\Transfers\TransferFiles;
use Illuminate\Contracts\Encryption\DecryptException;
use Illuminate\Contracts\Encryption\StringEncrypter;
use Illuminate\Contracts\Foundation\Application;
use Illuminate\Database\Eloquent\Model;
use Illuminate\Support\Facades\Auth;
use Illuminate\Support\Str;
use Inertia\Inertia;
use Symfony\Component\HttpFoundation\BinaryFileResponse;
use Symfony\Component\HttpFoundation\HeaderUtils;
use Symfony\Component\HttpFoundation\Response;

/**
 * The files of the runs that no one-time link answers, which the panel keeps for as long as those of queued exports.
 *
 * @internal
 */
final readonly class ActionFiles
{
    private const string PURPOSE = 'halogen.action.file';

    private const int PART = 65_536;

    public function __construct(private Application $app, private PanelDefinition $panel, private CurrentTenant $tenant, private StringEncrypter $encrypter) {}

    public function keep(Origin $origin, BoundAction $action, Response $download, ?string $record = null): KeptFile
    {
        $name = self::nameOf($download) ?? $action->name;
        $extension = strtolower(pathinfo($name, PATHINFO_EXTENSION));
        $kept = new KeptFile($origin, Str::ulid().'.'.(preg_match('/^[a-z0-9]{1,10}$/D', $extension) === 1 ? $extension : 'bin'), $name, $action->own()->isOpenable ?? false, $record);
        $contents = TransferFiles::temporary();
        ob_start(function (string $part) use ($contents): string {
            fwrite($contents, $part);

            return '';
        }, self::PART);
        try {
            $download->sendContent();
        } finally {
            ob_end_clean();
        }
        rewind($contents);
        (new TransferFiles($this->panel))->put($kept->path(), $contents);

        return $kept;
    }

    /**
     * Keeps the file of a request's run for the page that the run started on, which opens it or downloads it.
     *
     * @param  \Halogen\Resource<Model>  $resource
     */
    public function flash(Resource $resource, BoundAction $action, Response $download): void
    {
        self::show($this->details($this->keep(Origin::of($this->panel, $resource, $this->tenant), $action, $download)));
    }

    /** What the message under the bell offers of a queued run's file. A panel without pages has nowhere to offer it. */
    public function offer(KeptFile $kept): ?NotificationAction
    {
        if ($this->panel->renderer === null) {
            return null;
        }
        $token = $this->encrypter->encryptString(json_encode(['purpose' => self::PURPOSE, 'origin' => get_object_vars($kept->origin), 'file' => $kept->file, 'name' => $kept->name, 'isOpenable' => $kept->isOpenable, 'record' => $kept->record], JSON_THROW_ON_ERROR));
        $tenant = $kept->origin->tenant;

        return NotificationAction::make(Catalog::current()->message($kept->isOpenable ? 'actions.queued.open' : 'files.viewer.download'))
            ->runUrl(route("halogen.{$this->panel->id}.queued-runs.files", [...($tenant === null ? [] : ['tenant' => $tenant]), 'file' => $token], absolute: false))
            ->markAsRead();
    }

    /**
     * Opens the file of a token for the user whose run made it, or answers that the panel keeps it no longer. The user must
     * still reach the place where the action ran, and the record of a run on one when the policy says who views it. The
     * action isn't asked: a run often leaves its record in a state that the action doesn't take, and that `update` refuses.
     */
    public function open(string $token): bool
    {
        $kept = $this->read($token) ?? abort(404);
        $details = $this->app->make(PanelSession::class)->resume($kept->origin, function (Resource $resource) use ($kept): ?FileDetails {
            $access = $this->app->make(ResourceAccess::class);
            if ($kept->record !== null && $access->declaresView($resource)) {
                $access->authorize($resource, 'view', RecordQuery::ofRoute($resource, $kept->record)->firstOrFail());
            } else {
                $access->authorize($resource, 'viewAny');
            }

            return TransferFiles::isExpired($this->panel, $kept->id()) ? null : $this->details($kept);
        });
        if ($details === null || $details->downloadUrl === Absent::Property) {
            return false;
        }
        self::show($details);

        return true;
    }

    private function read(string $token): ?KeptFile
    {
        try {
            $read = json_decode($this->encrypter->decryptString($token), true);
        } catch (DecryptException) {
            return null;
        }
        if (! is_array($read) || ($read['purpose'] ?? null) !== self::PURPOSE) {
            return null;
        }
        /** @var array{origin: array{panel: string, user: int|string, resource: class-string<\Halogen\Resource<Model>>, tenant: string|null, parent: string|null, lens: string|null, relation: string|null, owner: string|null, locale: string, timezone: string}, file: string, name: string, isOpenable: bool, record: string|null} $read */
        $origin = new Origin(...$read['origin']);
        $tenant = $this->tenant->get();
        $isOwn = $origin->panel === $this->panel->id && (string) $origin->user === (string) Auth::id()
            && $origin->tenant === ($tenant === null ? null : $this->panel->tenancy->keyOf($tenant));

        return $isOwn ? new KeptFile($origin, $read['file'], $read['name'], $read['isOpenable'], $read['record']) : null;
    }

    private function details(KeptFile $kept): FileDetails
    {
        $details = $this->app->make(FileLinks::class)->details((new FileStorage)->onDisk($this->panel->filesDisk), $kept->path(), $kept->name);

        return $kept->isOpenable ? $details : new FileDetails($details->name, expiresAt: $details->expiresAt, downloadUrl: $details->downloadUrl, size: $details->size);
    }

    private static function show(FileDetails $file): void
    {
        // As an array, since a session keeps JSON.
        Inertia::flash('file', json_decode(json_encode($file, JSON_THROW_ON_ERROR), true));
    }

    private static function nameOf(Response $download): ?string
    {
        $parts = HeaderUtils::combine(HeaderUtils::split((string) $download->headers->get('Content-Disposition'), ';='));
        $encoded = $parts['filename*'] ?? null;
        if (is_string($encoded) && str_contains($encoded, "''")) {
            return rawurldecode(Str::after($encoded, "''"));
        }
        $name = $parts['filename'] ?? null;

        return is_string($name) ? $name : ($download instanceof BinaryFileResponse ? $download->getFile()->getFilename() : null);
    }
}
