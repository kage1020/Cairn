- *(cli)* `cairn info` prints a new `recommended test targets` row before `verified target`, so a
  pipeline that reads the rows by position finds `verified target` one line later.
  Every row's value starts two columns further right, to stay aligned under the longer label.
