<?php

declare(strict_types=1);

namespace Halogen\Files;

use Halogen\Action\BoundAction;
use Halogen\Collaboration\Document;
use Halogen\Http\Catalog;
use Halogen\PanelDefinition;
use Halogen\Schema\UploadToken;
use Illuminate\Container\Attributes\Scoped;
use Illuminate\Contracts\Cache\LockTimeoutException;
use Illuminate\Contracts\Encryption\DecryptException;
use Illuminate\Http\UploadedFile;
use Illuminate\Support\Facades\Auth;
use Illuminate\Support\Facades\Cache;
use Illuminate\Support\Facades\Crypt;
use Illuminate\Support\Facades\Date;
use Illuminate\Support\Facades\Storage;
use Illuminate\Support\Str;
use Illuminate\Validation\ValidationException;
use LogicException;
use RuntimeException;
use Symfony\Component\HttpFoundation\Response;

/**
 * Where a file waits for its form's save. The token that stands for it is encrypted, and only the user who sent the file
 * can save it: in the same panel and session, in the same field of the same form or modal, within a day. Whoever writes a
 * collaborative document may save the files that the others attach to it.
 *
 * @internal
 */
#[Scoped]
final readonly class Uploads
{
    public const string DIRECTORY = 'halogen-tmp';

    public const int LIFETIME_HOURS = 24;

    private const int TURN_SECONDS = 30;

    // Keeps any other value that the application encrypts from standing for a token.
    private const string PURPOSE = 'halogen.upload';

    private FileStorage $storage;

    public function __construct(private PanelDefinition $panel)
    {
        $this->storage = new FileStorage($panel->filesDisk);
    }

    /** What a field's uploads are for, which their tokens bind to. */
    public static function target(string $resource, string $field, ?BoundAction $action = null): string
    {
        return "resource:{$resource}:".($action === null ? '' : "action:{$action->path()}:")."field:{$field}";
    }

    /** @param Document|null $document The one that the file goes in, whose editors may each save it. */
    public function keep(UploadedFile $file, string $target, ?Document $document = null): UploadToken
    {
        if ($this->storage->isPublic() && ! $this->panel->security->allowsPublicFilesDisk) {
            throw new LogicException("The uploads of the [{$this->panel->id}] panel wait on [{$this->storage->name()}], a public disk, where anyone with their URL reads them. Name a private one with `filesDisk()`.");
        }
        $max = $this->panel->maxPendingUploadBytes;
        // The user's uploads take turns, so that two at once don't each count without the other.
        try {
            $path = $max === null ? $this->write($file) : Cache::lock('halogen.uploads:'.$this->directory(), self::TURN_SECONDS)->block(self::TURN_SECONDS, function () use ($file, $max): string {
                if ($this->waitingBytes() + $file->getSize() > $max) {
                    throw ValidationException::withMessages(['file' => Catalog::current()->message('uploads.quota')]);
                }

                return $this->write($file);
            });
        } catch (LockTimeoutException) {
            abort(Response::HTTP_LOCKED, Catalog::current()->message('errors.descriptions.locked'), ['Retry-After' => 1]);
        }

        return new UploadToken(Crypt::encryptString(json_encode([
            'purpose' => self::PURPOSE,
            'holder' => $document === null ? $this->holder() : self::editorsOf($document),
            'target' => $target,
            'disk' => $this->storage->name(),
            'path' => $path,
            'name' => FileName::clean($file->getClientOriginalName()),
            'expires' => now()->addHours(self::LIFETIME_HOURS)->getTimestamp(),
        ], JSON_THROW_ON_ERROR)));
    }

    private function write(UploadedFile $file): string
    {
        $path = $file->storeAs($this->directory(), Str::random(40), ['disk' => $this->storage->name(), 'visibility' => FileVisibility::Private->value]);
        if ($path === false) {
            throw new RuntimeException("The upload could not be written to the disk [{$this->storage->name()}].");
        }

        return $path;
    }

    private function directory(): string
    {
        return self::DIRECTORY.'/'.hash('xxh128', serialize($this->user()));
    }

    // One that no save can take any more doesn't count, even before `halogen:prune` deletes it, nor one that a save takes meanwhile.
    private function waitingBytes(): int
    {
        $disk = $this->storage->disk();
        $oldest = Date::now()->subHours(self::LIFETIME_HOURS)->getTimestamp();

        return array_sum(array_map(fn (string $path): int => rescue(fn (): int => $disk->lastModified($path) <= $oldest ? 0 : $disk->size($path), 0, report: false), $disk->files($this->directory())));
    }

    /** The upload that the token stands for, or null for one that this save can't take. */
    public function waiting(string $token, string $target, ?Document $document = null): ?WaitingUpload
    {
        try {
            $claims = json_decode(Crypt::decryptString($token), true);
        } catch (DecryptException) {
            return null;
        }
        $holders = [$this->holder(), ...($document === null ? [] : [self::editorsOf($document)])];
        if (! is_array($claims) || ($claims['purpose'] ?? null) !== self::PURPOSE || ! in_array($claims['holder'] ?? null, $holders, true)
            || ($claims['target'] ?? null) !== $target || ! is_int($claims['expires'] ?? null) || $claims['expires'] <= now()->getTimestamp()
            || ! is_string($claims['disk'] ?? null) || ! is_string($claims['path'] ?? null) || ! is_string($claims['name'] ?? null)) {
            return null;
        }
        $upload = new WaitingUpload(new FileStorage($claims['disk']), $claims['path'], $claims['name']);

        return $upload->exists() ? $upload : null;
    }

    /** Deletes the uploads that no save took in time. */
    public static function prune(string $disk): int
    {
        $oldest = Date::now()->subHours(self::LIFETIME_HOURS)->getTimestamp();
        $files = array_filter(Storage::disk($disk)->allFiles(self::DIRECTORY), fn (string $path): bool => Storage::disk($disk)->lastModified($path) <= $oldest);
        if (! Storage::disk($disk)->delete(array_values($files))) {
            throw new RuntimeException("The disk [{$disk}] kept uploads that are past their time.");
        }

        return count($files);
    }

    /** @return list<string> */
    private function holder(): array
    {
        return [$this->panel->id, ...$this->user(), session()->token()];
    }

    /** @return array{document: array<string, string>} */
    private static function editorsOf(Document $document): array
    {
        return ['document' => $document->columns()];
    }

    /** @return array{string, string} */
    private function user(): array
    {
        $id = Auth::id() ?? throw new LogicException('Only a user who logged in uploads a file.');

        return [$this->panel->guard, (string) $id];
    }
}
