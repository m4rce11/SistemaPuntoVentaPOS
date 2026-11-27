package Principal.SistemaPuntoVentaPOS.Librerias;

import javafx.collections.FXCollections;
import javafx.collections.ObservableList;

public class ListCrud<T> {

    private ObservableList<T> datos;

    public ListCrud() {
        datos = FXCollections.observableArrayList();
    }

    // CREATE
    public boolean agregar(T objeto) {
        if (datos.contains(objeto)) {
            return false;
        }
        return datos.add(objeto);
    }

    // READ
    public T buscar(T objeto) {
        int posicion = datos.indexOf(objeto);
        if (posicion == -1) {
            return null;
        }
        return datos.get(posicion);
    }

    public ObservableList<T> obtenerTodos() {
        return datos;
    }

    // UPDATE
    public boolean modificar(T objeto) {
        int posicion = datos.indexOf(objeto);
        if (posicion == -1) {
            return false;
        }
        datos.set(posicion, objeto);
        return true;
    }

    // DELETE
    public boolean eliminar(T objeto) {
        return datos.remove(objeto);
    }

    public int cantidad() {
        return datos.size();
    }
}
