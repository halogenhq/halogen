<?php

declare(strict_types=1);

namespace Halogen\Documents\Testing;

use Halogen\Documents\Document;
use Halogen\Documents\DocumentSend;
use Halogen\Documents\KeptDocument;
use Halogen\Documents\KeptDocuments;
use Illuminate\Database\Eloquent\Model;
use PHPUnit\Framework\Assert;

/** Assertions over the files that the plugin keeps, for a test case. Without a browser, print with `Pdf::fake()`. */
trait InteractsWithDocuments
{
    /**
     * Asserts that the plugin keeps the record's document and that its file is on its disk, and returns the newest version, of
     * whichever tenant: a test is in none.
     *
     * @template TModel of Model
     *
     * @param  class-string<Document<TModel>>  $document
     * @param  TModel  $record
     * @param  string  $key  One of the document's `keysUsing()`.
     */
    public static function assertDocumentKept(string $document, Model $record, string $key = ''): KeptDocument
    {
        $kept = app(KeptDocuments::class)->ofRecord(KeptDocument::query(), app($document), $record, $key)->latest('id')->first();
        Assert::assertNotNull($kept, "The record has no kept [{$document}].");
        Assert::assertNotSame('', $kept->contents(), "The kept [{$document}] is an empty file.");

        return $kept;
    }

    /**
     * Asserts that the newest version of the record's document went to an address, and returns the email's row.
     *
     * @template TModel of Model
     *
     * @param  class-string<Document<TModel>>  $document
     * @param  TModel  $record
     * @param  string  $key  One of the document's `keysUsing()`.
     */
    public static function assertDocumentSent(string $document, Model $record, string $to, string $key = ''): DocumentSend
    {
        $sent = DocumentSend::query()
            ->where('document_id', self::assertDocumentKept($document, $record, $key)->id)
            ->where('recipient', $to)
            ->latest('id')
            ->first();
        Assert::assertNotNull($sent, "The newest [{$document}] of the record went to no [{$to}].");

        return $sent;
    }
}
