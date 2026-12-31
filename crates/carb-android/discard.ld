/* Nothing unwinds (panic = "abort"), so the tables for it are thrown away, and so is
   the note about who has compiled this. INSERT keeps lld's own layout: without it the
   program headers leave the first segment and Android refuses the library ("can't find loaded phdr"). */
SECTIONS { /DISCARD/ : { *(.eh_frame .eh_frame.*) *(.gcc_except_table .gcc_except_table.*) *(.comment) } } INSERT AFTER .text;
