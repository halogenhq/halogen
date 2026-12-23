<?php

declare(strict_types=1);

use Halogen\Eloquent\Dialect;
use Halogen\Tests\Fixtures\Models\Post;
use Halogen\Tests\TestCase;
use Illuminate\Support\Facades\DB;

uses(TestCase::class);

// Answers for the server's version, which tells MariaDB from MySQL, and speaks to no server.
function server(string $version): PDO
{
    return new class($version) extends PDO
    {
        public function __construct(private readonly string $version) {}

        public function getAttribute(int $attribute): string
        {
            return $this->version;
        }
    };
}

it('writes a search and a sort in the SQL of the engine', function (string $driver, string $version, string $where, string $ascending, string $descending) {
    config(['database.connections.other' => ['driver' => $driver, 'database' => 'blog', 'prefix' => '']]);
    DB::connection('other')->setPdo(server($version));

    $search = Post::on('other');
    Dialect::whereContains($search, 'title', '50%_!');
    expect($search->toSql())->toEndWith("where {$where} escape '!'")->and($search->getBindings())->toBe(['%50!%!_!!%']);

    foreach ([[SortDirection::Ascending, $ascending], [SortDirection::Descending, $descending]] as [$direction, $order]) {
        $sort = Post::on('other');
        Dialect::orderBy($sort, 'title', $direction);
        expect($sort->toSql())->toEndWith("order by {$order}");
    }
})->with([
    'SQLite' => ['sqlite', '3.50.0', '"posts"."title" like ?', 'title is null asc, title collate nocase asc', 'title collate nocase desc'],
    'PostgreSQL' => ['pgsql', '18.0', 'unaccent(cast("posts"."title" as text)) ilike unaccent(?)', 'title asc', 'title is null asc, title desc'],
    'MySQL' => ['mysql', '8.4.0', 'convert(`posts`.`title` using utf8mb4) collate utf8mb4_0900_ai_ci like ?', 'title is null asc, title asc', 'title desc'],
    'MariaDB' => ['mariadb', '11.8.2-MariaDB', 'convert(`posts`.`title` using utf8mb4) collate utf8mb4_uca1400_ai_ci like ?', 'title is null asc, title asc', 'title desc'],
    'MariaDB through the driver of MySQL' => ['mysql', '11.8.2-MariaDB', 'convert(`posts`.`title` using utf8mb4) collate utf8mb4_uca1400_ai_ci like ?', 'title is null asc, title asc', 'title desc'],
]);
