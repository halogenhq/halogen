<?php

declare(strict_types=1);

use Halogen\Eloquent\Dialect;
use Halogen\Eloquent\SearchFolding;
use Halogen\Table\Collation;
use Halogen\Table\Nulls;
use Halogen\Table\Ordering;
use Halogen\Tests\Fixtures\Models\Post;
use Halogen\Tests\Fixtures\Models\User;
use Halogen\Tests\TestCase;
use Illuminate\Support\Facades\Cache;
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
    Cache::shouldReceive('memo->remember')->andReturn(['title' => ['nullable' => true, 'kind' => 'text']]);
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
    'SQLite, through a driver that takes no function' => ['sqlite', '3.50.0', '"posts"."title" like ?', '"posts"."title" is null asc, "posts"."title" collate nocase asc', '"posts"."title" collate nocase desc'],
    'PostgreSQL' => ['pgsql', '18.0', 'unaccent(cast("posts"."title" as text)) ilike unaccent(?)', '"posts"."title" asc', '"posts"."title" is null asc, "posts"."title" desc'],
    'MySQL' => ['mysql', '8.4.0', 'convert(`posts`.`title` using utf8mb4) collate utf8mb4_0900_ai_ci like ?', '`posts`.`title` is null asc, `posts`.`title` asc', '`posts`.`title` desc'],
    'MariaDB' => ['mariadb', '11.8.2-MariaDB', 'convert(`posts`.`title` using utf8mb4) collate utf8mb4_uca1400_ai_ci like ?', '`posts`.`title` is null asc, `posts`.`title` asc', '`posts`.`title` desc'],
    'MariaDB through the driver of MySQL' => ['mysql', '11.8.2-MariaDB', 'convert(`posts`.`title` using utf8mb4) collate utf8mb4_uca1400_ai_ci like ?', '`posts`.`title` is null asc, `posts`.`title` asc', '`posts`.`title` desc'],
]);

it('leaves the index of a column that takes no null, or no text, of use', function (string $driver, string $version, string $title, string $fee, SortDirection $direction) {
    Cache::shouldReceive('memo->remember')->andReturn(['title' => ['nullable' => false, 'kind' => 'text'], 'fee' => ['nullable' => false, 'kind' => 'a number'], 'id' => ['nullable' => false, 'kind' => 'a number']]);
    config(['database.connections.other' => ['driver' => $driver, 'database' => 'blog', 'prefix' => '']]);
    DB::connection('other')->setPdo(server($version));

    foreach (['title' => $title, 'fee' => $fee, 'id' => str_replace('fee', 'id', $fee)] as $column => $order) {
        $sort = Post::on('other');
        Dialect::orderBy($sort, $column, $direction);
        expect($sort->toSql())->toEndWith("order by {$order}");
    }
})->with([
    'SQLite' => ['sqlite', '3.50.0', '"posts"."title" collate nocase asc', '"posts"."fee" asc', SortDirection::Ascending],
    'PostgreSQL' => ['pgsql', '18.0', '"posts"."title" desc', '"posts"."fee" desc', SortDirection::Descending],
    'MariaDB' => ['mariadb', '11.8.2-MariaDB', '`posts`.`title` asc', '`posts`.`fee` asc', SortDirection::Ascending],
]);

it('runs the subquery of an order once where the engine names the place of the nulls', function (string $driver, string $version, string $ascending, string $descending) {
    config(['database.connections.other' => ['driver' => $driver, 'database' => 'blog', 'prefix' => '']]);
    DB::connection('other')->setPdo(server($version));

    foreach ([[SortDirection::Ascending, $ascending], [SortDirection::Descending, $descending]] as [$direction, $order]) {
        $sort = Post::on('other');
        Dialect::orderByValue($sort, '(select max(fee) from bids where bids.kind = ?)', $direction, ['open']);
        expect(str_replace('(select max(fee) from bids where bids.kind = ?)', 'top', $sort->toSql()))->toEndWith("order by {$order}")
            ->and($sort->getBindings())->toHaveCount(substr_count($order, 'top'));
    }
})->with([
    'SQLite' => ['sqlite', '3.50.0', 'top collate nocase asc nulls last', 'top collate nocase desc'],
    'SQLite before 3.30' => ['sqlite', '3.26.0', 'top is null asc, top collate nocase asc', 'top collate nocase desc'],
    'PostgreSQL' => ['pgsql', '18.0', 'top asc', 'top desc nulls last'],
    'MySQL' => ['mysql', '8.4.0', 'top is null asc, top asc', 'top desc'],
    'MariaDB' => ['mariadb', '11.8.2-MariaDB', 'top is null asc, top asc', 'top desc'],
]);

it('finds a term whatever its case and its accents', function (string $term, bool $isFound) {
    $ada = User::query()->create(['name' => 'Ada Lovelace', 'email' => 'ada@example.com', 'password' => 'secret-password'])->id;
    Post::query()->forceCreate(['author_id' => $ada, 'title' => 'Phở Đặc Biệt: 50% off_the_menu! Straße, SMØRREBRØD, 東京']);
    Post::query()->forceCreate(['author_id' => $ada, 'title' => 'Coffee']);
    $query = Post::query();
    Dialect::whereContains($query, 'title', $term);

    expect($query->count())->toBe($isFound ? 1 : 0);
})->with([
    ['pho', true], ['PHỞ', true], ["Pho\u{031B}\u{0309}", true], ['dac biet', true], ['ĐẶC', true], ['smorrebrod', true], ['東京', true],
    ['50% off_the', true], ['menu!', true], ['50_ off', false], ['p%o', false], ['phu', false],
]);

it('folds the case and the accents of text alone', function (string $text, string $folded) {
    expect(SearchFolding::fold($text))->toBe($folded);
})->with([['PHỞ', 'pho'], ['Œuvre', 'oeuvre'], ['Straße', 'strasse'], ['İstanbul', 'istanbul'], ['हिन्दी', 'हिन्दी'], ["caf\xE9", "caf\xE9"], ['', '']]);

it('puts the records without a value last in both directions', function () {
    $ada = User::query()->create(['name' => 'Ada Lovelace', 'email' => 'ada@example.com', 'password' => 'secret-password'])->id;
    foreach (['b' => '2026-02-01', 'none' => null, 'a' => '2026-01-01'] as $title => $date) {
        Post::query()->forceCreate(['author_id' => $ada, 'title' => $title, 'published_at' => $date]);
    }
    foreach ([[SortDirection::Ascending, ['a', 'b', 'none']], [SortDirection::Descending, ['b', 'a', 'none']]] as [$direction, $titles]) {
        $query = Post::query();
        Dialect::orderBy($query, 'published_at', $direction);
        expect($query->pluck('title')->all())->toBe($titles);
    }
});

it('compares codes as they are written in the SQL of the engine', function (string $driver, string $version, string $where, string $ascending, string $descending) {
    Cache::shouldReceive('memo->remember')->andReturn(['title' => ['nullable' => true, 'text' => true]]);
    config(['database.connections.other' => ['driver' => $driver, 'database' => 'blog', 'prefix' => '']]);
    DB::connection('other')->setPdo(server($version));

    $search = Post::on('other');
    Dialect::whereContainsExactly($search, 'title', '50%');
    expect($search->toSql())->toEndWith("where {$where}")->and($search->getBindings())->toBe([$driver === 'sqlite' ? '50%' : '%50!%%']);

    foreach ([[SortDirection::Ascending, $ascending], [SortDirection::Descending, $descending]] as [$direction, $order]) {
        $sort = Post::on('other');
        Dialect::orderBy($sort, 'title', $direction, new Ordering(Nulls::First, Collation::Binary));
        expect($sort->toSql())->toEndWith("order by {$order}");
    }
})->with([
    'SQLite' => ['sqlite', '3.50.0', 'instr("posts"."title", ?) > 0', '"posts"."title" collate binary asc', '"posts"."title" is null desc, "posts"."title" collate binary desc'],
    'PostgreSQL' => ['pgsql', '18.0', "cast(\"posts\".\"title\" as text) like ? escape '!'", '"posts"."title" is null desc, "posts"."title" collate "C" asc', '"posts"."title" collate "C" desc'],
    'MySQL' => ['mysql', '8.4.0', "convert(`posts`.`title` using utf8mb4) collate utf8mb4_bin like ? escape '!'", 'convert(`posts`.`title` using utf8mb4) collate utf8mb4_bin asc', '`posts`.`title` is null desc, convert(`posts`.`title` using utf8mb4) collate utf8mb4_bin desc'],
]);

it('tells the case and the accents of an exact search apart', function (string $term, bool $isFound) {
    $ada = User::query()->create(['name' => 'Ada Lovelace', 'email' => 'ada@example.com', 'password' => 'secret-password'])->id;
    Post::query()->forceCreate(['author_id' => $ada, 'title' => 'SKU-50%_Phở']);
    $query = Post::query();
    Dialect::whereContainsExactly($query, 'title', $term);

    expect($query->count())->toBe($isFound ? 1 : 0);
})->with([['SKU-50%', true], ['Phở', true], ['sku-50%', false], ['Pho', false], ['50_', false]]);
