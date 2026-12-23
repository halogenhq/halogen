<?php

declare(strict_types=1);

namespace App\Stores;

use App\Models\MediaFile;
use App\Models\Post;
use Closure;
use Halogen\Eloquent\Columns;
use Halogen\Stores\ChecksExistence;
use Halogen\Stores\DeletesRecords;
use Halogen\Stores\FindsRecords;
use Halogen\Stores\RecordStore;
use Halogen\Stores\StaleSave;
use Halogen\Stores\UpdatesRecords;
use Halogen\Stores\VersionsRecords;
use Halogen\Table\SourcePage;
use Halogen\Table\SourceQuery;
use Illuminate\Contracts\Cache\LockTimeoutException;
use Illuminate\Contracts\Filesystem\Filesystem;
use Illuminate\Database\Eloquent\Collection as Posts;
use Illuminate\Database\Eloquent\Model;
use Illuminate\Support\Collection;
use Illuminate\Support\Facades\Cache;
use Illuminate\Support\Facades\DB;
use Illuminate\Support\Facades\Storage;
use Illuminate\Support\Str;
use Illuminate\Validation\ValidationException;
use SortDirection;
use Symfony\Component\HttpKernel\Exception\HttpException;
use Throwable;

/**
 * The images that writers attach to their articles in the rich editor, which keeps them in the private disk's `posts/`.
 * The publisher's one photo desk keeps them for both titles, so the store reads no tenant.
 *
 * @extends RecordStore<MediaFile>
 *
 * @implements FindsRecords<MediaFile>
 * @implements UpdatesRecords<MediaFile>
 * @implements VersionsRecords<MediaFile>
 */
final class MediaStore extends RecordStore implements ChecksExistence, DeletesRecords, FindsRecords, UpdatesRecords, VersionsRecords
{
    private const string FOLDER = 'posts';

    // Those that the rich editor takes.
    private const array EXTENSIONS = ['jpg', 'jpeg', 'png', 'webp'];

    // A change holds the library this long at most, and another waits for it as long.
    private const int LOCK_SECONDS = 30;

    protected string $model = MediaFile::class;

    public function records(SourceQuery $query): SourcePage
    {
        $search = Str::lower(trim($query->search ?? ''));
        $images = (new Collection(self::disk()->files(self::FOLDER)))->map(fn (string $path): string => basename($path))
            ->filter(fn (string $name): bool => $search === '' || Str::contains(Str::lower($name), $search))
            ->map($this->find(...))->filter()->values();
        $sorted = $images->sortBy(array_map(
            fn (string $column, SortDirection $direction): array => [$column, $direction === SortDirection::Descending ? 'desc' : 'asc'],
            array_keys($query->sort),
            array_values($query->sort),
        ));

        return new SourcePage($sorted->slice($query->offset(), $query->perPage)->values(), $images->count());
    }

    public function sortable(Columns $image): array
    {
        return [$image->name, $image->size, $image->modified_at];
    }

    public function isSearchable(): bool
    {
        return true;
    }

    public function find(string $key): ?MediaFile
    {
        if (! self::isImageName($key) || ! self::disk()->exists(self::path($key))) {
            return null;
        }

        return (new MediaFile)->forceFill([
            'name' => $key,
            'image' => self::path($key),
            'size' => self::disk()->size(self::path($key)),
            'modified_at' => self::disk()->lastModified(self::path($key)),
        ]);
    }

    /** Every editor finds every image, so one that `find()` doesn't give is gone. */
    public function exists(string $key): bool
    {
        return $this->find($key) !== null;
    }

    public function version(Model $image): string
    {
        return "{$image->modified_at->getTimestamp()}:{$image->size}";
    }

    /**
     * Renames the image, in the articles that show it too. The disk's move replaces a file at its destination, so the name is
     * read with the library locked: of two editors who give two images one name, the second learns that it is taken.
     */
    public function update(string $key, Model $image, ?string $version): Model
    {
        return self::locked(function () use ($key, $image, $version): MediaFile {
            $current = $this->find($key) ?? abort(404);
            if ($version !== null && $version !== $this->version($current)) {
                throw new StaleSave($current);
            }
            $name = trim($image->name);
            if ($name === $key) {
                return $current;
            }
            if (! self::isImageName($name) || self::extension($name) !== self::extension($key)) {
                throw ValidationException::withMessages(['name' => __('Give the image a file name without slashes that keeps its extension.')]);
            }
            if (self::disk()->exists(self::path($name))) {
                throw ValidationException::withMessages(['name' => __('Another image of the library has this name.')]);
            }
            self::disk()->move(self::path($key), self::path($name));
            try {
                self::follow($key, $name);
            } catch (Throwable $failure) {
                // The articles still show the image by its old name.
                self::disk()->move(self::path($name), self::path($key));

                throw $failure;
            }

            return $this->find($name) ?? abort(404);
        });
    }

    public function delete(string $key): void
    {
        self::locked(function () use ($key): void {
            $this->find($key) ?? abort(404);
            self::disk()->delete(self::path($key));
        });
    }

    /** @return Posts<int, Post> */
    public static function articlesShowing(string $name, bool $isLocked = false): Posts
    {
        $reference = self::reference($name);

        // LIKE takes _ and % for any character, so another image's name may match too.
        return Post::query()->whereLike('content', "%{$reference}%", caseSensitive: true)->lock($isLocked)->get()
            ->filter(fn (Post $post): bool => str_contains($post->content ?? '', $reference));
    }

    /** Locks the articles first: a save of one waits for the rename, and then finds its version stale. */
    private static function follow(string $from, string $to): void
    {
        DB::transaction(function () use ($from, $to): void {
            foreach (self::articlesShowing($from, isLocked: true) as $post) {
                $post->forceFill([
                    'content' => str_replace(self::reference($from), self::reference($to), $post->content ?? ''),
                    'lock_version' => $post->lock_version + 1,
                ])->save();
            }
        });
    }

    /**
     * @template TResult
     *
     * @param  Closure(): TResult  $change
     * @return TResult
     */
    private static function locked(Closure $change): mixed
    {
        try {
            return Cache::lock('forge.media-library', self::LOCK_SECONDS)->block(self::LOCK_SECONDS, $change);
        } catch (LockTimeoutException $timeout) {
            throw new HttpException(423, previous: $timeout);
        }
    }

    private static function disk(): Filesystem
    {
        return Storage::disk('local');
    }

    private static function path(string $name): string
    {
        return self::FOLDER."/{$name}";
    }

    /** Of the content's `<img>`. */
    private static function reference(string $name): string
    {
        return 'data-id="'.self::path($name).'"';
    }

    /** A name that leaves the folder through no slash, and hides behind no leading dot. */
    private static function isImageName(string $name): bool
    {
        return preg_match('/^[^.\\/\\\\\p{C}][^\\/\\\\\p{C}]*$/Du', $name) === 1 && in_array(self::extension($name), self::EXTENSIONS, true);
    }

    private static function extension(string $name): string
    {
        return Str::lower(pathinfo($name, PATHINFO_EXTENSION));
    }
}
