<?php

declare(strict_types=1);

namespace Halogen\Doctor;

use Halogen\Entries\FileEntry;
use Halogen\Entries\ImageEntry;
use Halogen\Files\FileStorage;
use Halogen\Files\HoldsFiles;
use Halogen\Form\FormTree;
use Halogen\Resource;
use Halogen\Table\ImageColumn;
use Illuminate\Database\Eloquent\Model;
use Illuminate\Support\Str;
use LogicException;
use TypeError;

/**
 * The links of `config/filesystems.php`, through which a web server reaches the files of a local public disk.
 *
 * @internal
 */
final class StorageLinks
{
    /**
     * @param  array<\Halogen\Resource<Model>>  $resources
     * @return list<string>
     */
    public static function problems(array $resources): array
    {
        /** @var array<string, string> $links */
        $links = config()->array('filesystems.links', [public_path('storage') => storage_path('app/public')]);
        $problems = [];
        foreach (array_unique(array_merge(...array_map(self::publicDisks(...), array_values($resources)))) as $disk) {
            $config = config("filesystems.disks.{$disk}");
            if (! is_array($config) || ($config['driver'] ?? null) !== 'local' || ($config['serve'] ?? false) === true || ! is_string($config['root'] ?? null)) {
                continue;
            }
            $link = array_find_key($links, fn (string $target): bool => str_starts_with("{$config['root']}/", rtrim($target, '/').'/'));
            if (is_string($link) && ! file_exists($link)) {
                $problems[] = "The files of the [{$disk}] disk have addresses under [".Str::after($link, base_path().DIRECTORY_SEPARATOR).'], which isn\'t there, so their images are broken: run `php artisan storage:link`.';
            }
        }

        return $problems;
    }

    /**
     * @param  \Halogen\Resource<Model>  $resource
     * @return list<string>
     */
    private static function publicDisks(Resource $resource): array
    {
        try {
            $declared = [...FormTree::declared($resource->resolveForm()->fields), ...$resource->resolveTable()->columns, ...$resource->resolveInfolist()->entries ?? []];
        } catch (LogicException|TypeError) {
            // The boot check says which part it is.
            return [];
        }
        $storages = array_map(fn (object $part): ?FileStorage => $part instanceof HoldsFiles && $part->takesFiles() || $part instanceof ImageColumn || $part instanceof ImageEntry || $part instanceof FileEntry ? $part->storage() : null, array_values($declared));

        return array_values(array_map(fn (FileStorage $storage): string => $storage->name(), array_filter($storages, fn (?FileStorage $storage): bool => $storage?->isPublic() === true)));
    }
}
