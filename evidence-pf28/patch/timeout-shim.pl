#!/usr/bin/perl
# macOS shim for coreutils timeout(1): timeout SECONDS CMD ARGS... (evidence disclosure: test-env only)
my $s = shift @ARGV; $s =~ s/s$//;
my $pid = fork(); if ($pid == 0) { exec @ARGV or exit 127; }
local $SIG{ALRM} = sub { kill 'TERM', $pid; waitpid($pid,0); exit 124; };
alarm $s; waitpid($pid, 0); alarm 0; exit($? >> 8);
