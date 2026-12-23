<?php

declare(strict_types=1);

use Halogen\DevMcp\Redaction;

it("takes out the application's URL, times, secrets and drawings", function () {
    $schema = json_decode(<<<'JSON'
        {
            "url": "http://localhost:8001/admin/posts?page=2",
            "download": "http://localhost:8001/files/cover.png?expires=1700000000&signature=a1b2",
            "elsewhere": "https://example.com/feed",
            "default": "2026-12-04T10:00:00Z",
            "local": "2026-12-04 10:00:00",
            "date": "2026-12-04",
            "time": "10:00",
            "_token": "csrf",
            "iconNodes": { "book": [] },
            "props": [{ "client_secret": "s3cret", "apiKey": ["k"], "name": "password", "iconNodes": {} }],
            "properties": { "password": { "type": "string" } },
            "empty": {}
        }
        JSON);

    expect(json_encode((new Redaction('http://localhost:8001'))->of($schema), JSON_UNESCAPED_SLASHES))->toBe(json_encode([
        'url' => '{APP_URL}/admin/posts?page=2',
        'download' => '{APP_URL}/files/cover.png?expires=1700000000&signature=[redacted]',
        'elsewhere' => 'https://example.com/feed',
        'default' => '[timestamp]',
        'local' => '[timestamp]',
        'date' => '2026-12-04',
        'time' => '10:00',
        '_token' => '[redacted]',
        'props' => [['client_secret' => '[redacted]', 'apiKey' => '[redacted]', 'name' => 'password']],
        'properties' => ['password' => ['type' => 'string']],
        'empty' => new stdClass,
    ], JSON_UNESCAPED_SLASHES));
});
