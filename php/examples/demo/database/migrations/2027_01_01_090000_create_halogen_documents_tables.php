<?php

use Illuminate\Database\Migrations\Migration;
use Illuminate\Database\Schema\Blueprint;
use Illuminate\Support\Facades\Schema;

return new class extends Migration
{
    public function up(): void
    {
        Schema::create('halogen_documents', function (Blueprint $table): void {
            $table->id();
            $table->string('document', 64);
            $table->string('record_type', 100);
            $table->string('record_key', 64);
            // Empty without a tenant or a key, since a unique index takes no null as equal to another.
            $table->string('tenant', 64)->default('');
            $table->string('document_key', 64)->default('');
            $table->unsignedInteger('version');
            $table->string('disk');
            $table->string('path');
            $table->string('name');
            $table->unsignedBigInteger('size');
            $table->string('made_by')->nullable();
            $table->timestamps();
            $table->unique(['document', 'record_type', 'record_key', 'tenant', 'document_key', 'version'], 'halogen_documents_version_unique');
            $table->index(['record_type', 'record_key']);
            $table->index('tenant');
        });
        Schema::create('halogen_document_sends', function (Blueprint $table): void {
            $table->id();
            $table->foreignId('document_id')->constrained('halogen_documents')->cascadeOnDelete();
            $table->string('recipient');
            $table->string('sent_by')->nullable();
            $table->timestamps();
        });
    }

    public function down(): void
    {
        Schema::dropIfExists('halogen_document_sends');
        Schema::dropIfExists('halogen_documents');
    }
};
