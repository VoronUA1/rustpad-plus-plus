use super::*;
use rfd::FileDialog;

impl Pad {
    fn project_job<T: Send + 'static>(
        &mut self,
        i: usize,
        w: &mut Window,
        cx: &mut Context<Self>,
        job: impl FnOnce() -> anyhow::Result<Option<T>> + Send + 'static,
        apply: impl FnOnce(&mut Self, T, &mut Window, &mut Context<Self>) + 'static,
    ) {
        self.waiting = true;
        self.projects.generation[i] += 1;
        let generation = self.projects.generation[i];
        self.work(
            w,
            cx,
            move || Ok(job()),
            move |pad, result, w, cx| {
                pad.waiting = false;
                if pad.projects.generation[i] != generation {
                    return;
                }
                match result {
                    Ok(Some(value)) => apply(pad, value, w, cx),
                    Ok(None) => pad.project_cancel(w, cx),
                    Err(err) => {
                        pad.project_cancel(w, cx);
                        pad.alert(pad.settings.tr(&format!("{err:#}")).to_owned(), cx)
                    }
                }
            },
        )
    }

    pub fn load_project(&mut self, i: usize, path: Option<PathBuf>, w: &mut Window, cx: &mut Context<Self>) {
        self.project_job(
            i,
            w,
            cx,
            move || {
                let Some(path) = path.or_else(|| FileDialog::new().pick_file()) else {
                    return Ok(None);
                };
                Tree::load(path).map(Some)
            },
            move |pad, tree, w, cx| {
                pad.install_tree(i, tree);
                pad.project_done(w, cx);
            },
        )
    }

    pub fn save_project(
        &mut self,
        i: usize,
        path: Option<PathBuf>,
        copy: bool,
        w: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let tree = self.projects.trees[i].clone();
        let extension = self.document_extension("EDIT_WORKSPACEFILEEXT").unwrap_or("xml");
        let name = tree
            .path
            .as_deref()
            .and_then(|p| p.file_name())
            .map_or_else(|| format!("workspace.{extension}"), |s| s.to_string_lossy().into_owned());
        self.project_job(
            i,
            w,
            cx,
            move || {
                let Some(path) = path.or_else(|| FileDialog::new().set_file_name(name).save_file()) else {
                    return Ok(None);
                };
                anyhow::ensure!(
                    !copy || tree.path.as_ref() != Some(&path),
                    "Choose a different file for the copy."
                );
                tree.save(path).map(Some)
            },
            move |pad, tree, w, cx| {
                if !copy {
                    let mut saved = tree;
                    saved.selection = pad.projects.trees[i].selection.clone();
                    pad.install_tree(i, saved);
                }
                pad.project_continue(w, cx);
            },
        );
    }

    pub(super) fn relink_project(&mut self, i: usize, path: PathBuf, w: &mut Window, cx: &mut Context<Self>) {
        self.project_job(
            i,
            w,
            cx,
            move || Ok(Some(Node::checked_file(path))),
            move |pad, entry, w, cx| {
                pad.projects.trees[i].relink(entry);
                pad.project_done(w, cx);
            },
        )
    }

    pub fn add_project_files(
        &mut self,
        i: usize,
        paths: Option<Vec<PathBuf>>,
        directory: bool,
        w: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let route = self.projects.trees[i].selection.clone();
        let depth = route.len();
        self.project_job(
            i,
            w,
            cx,
            move || {
                let picked = paths.or_else(|| {
                    if directory {
                        FileDialog::new().pick_folder().map(|p| vec![p])
                    } else {
                        FileDialog::new().pick_files()
                    }
                });
                let Some(paths) = picked else {
                    return Ok(None);
                };
                let mut nodes = vec![];
                for path in paths {
                    if path.is_dir() {
                        nodes.extend(Tree::directory(&path, depth)?);
                    } else {
                        nodes.push(Node::checked_file(path));
                    }
                }
                Ok(Some(nodes))
            },
            move |pad, nodes, w, cx| {
                let tree = &mut pad.projects.trees[i];
                tree.selection = route;
                tree.add(nodes);
                pad.project_done(w, cx)
            },
        )
    }
}
