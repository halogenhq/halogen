<?php

declare(strict_types=1);

use Halogen\DevMcp\Docs;
use Halogen\DevMcp\Refusal;

/** @return object{pages: list<mixed>, cases: list<object{description: string, tool: string, arguments: object{query?: string, page?: string, heading?: string}, answer?: mixed, error?: string}>} */
function docsSearch(): object
{
    /** @var object{pages: list<mixed>, cases: list<object{description: string, tool: string, arguments: object{query?: string, page?: string, heading?: string}, answer?: mixed, error?: string}>} */
    return json_decode((string) file_get_contents(__DIR__.'/../../../conformance/dev-mcp/search.json'), flags: JSON_THROW_ON_ERROR);
}

it('searches and reads the docs by the rule that every language has', function () {
    $file = docsSearch();
    $copy = (string) tempnam(sys_get_temp_dir(), 'docs');
    file_put_contents($copy, json_encode(['pages' => $file->pages]));
    $docs = new Docs($copy);

    foreach ($file->cases as $case) {
        $asked = $case->arguments;
        try {
            $answer = $case->tool === 'read-doc' ? $docs->read($asked->page ?? '', $asked->heading ?? null) : ['matches' => $docs->search($asked->query ?? '', $asked->page ?? null)];
            expect($answer)->toEqual(json_decode((string) json_encode($case->answer ?? null), true), $case->description);
        } catch (Refusal $refusal) {
            expect($refusal->getMessage())->toBe($case->error ?? null, $case->description);
        }
    }
    unlink($copy);
});

it('says where the docs are in a build without their copy', function () {
    expect(fn () => (new Docs('/nowhere/docs.json'))->read('forms/select', null))->toThrow(Refusal::class, 'This build of Halogen holds no docs. Read them at https://halogenhq.dev.');
});
